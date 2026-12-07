use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};

use crate::cli::PatchArgs;

const BEGIN: &str = "<!-- aic:capabilities:begin -->";
const END: &str = "<!-- aic:capabilities:end -->";
const DEFAULT_CONTENT: &str = include_str!("../../templates/capabilities.md");

pub fn run(args: PatchArgs) -> Result<()> {
    let custom_file = args.file.is_some();
    let target = match args.file {
        Some(path) => path,
        None => choose_target()?,
    };

    let original = if target.exists() {
        fs::read_to_string(&target)
            .with_context(|| format!("读取文件失败: {}", target.display()))?
    } else if custom_file {
        bail!("文件不存在: {}", target.display());
    } else {
        String::new()
    };

    let content = if let Some(text) = args.text {
        text
    } else if args.stdin {
        let mut text = String::new();
        io::stdin()
            .read_to_string(&mut text)
            .context("读取 stdin 失败")?;
        text
    } else {
        let initial = extract_block(&original)?
            .filter(|text| !text.trim().is_empty())
            .unwrap_or_else(|| DEFAULT_CONTENT.to_string());
        prompt_block_content(&initial)?
    };

    let updated = patch_block(&original, &content)?;
    if updated == original {
        println!("无变化: {}", target.display());
        return Ok(());
    }

    if let Some(parent) = target.parent().filter(|path| !path.as_os_str().is_empty()) {
        fs::create_dir_all(parent)
            .with_context(|| format!("创建目录失败: {}", parent.display()))?;
    }
    if target.exists() {
        let backup = backup_path(&target);
        fs::copy(&target, &backup).with_context(|| format!("备份失败: {}", backup.display()))?;
        println!("备份: {}", backup.display());
    }
    fs::write(&target, updated).with_context(|| format!("写入文件失败: {}", target.display()))?;
    println!("已更新: {}", target.display());
    Ok(())
}

fn choose_target() -> Result<PathBuf> {
    let default = default_pish_agents_path();
    println!("目标文件:");
    println!("  1) {} (默认)", default.display());
    println!("  2) 手动输入完整路径");
    loop {
        match read_line("选择 [1]: ")?.as_str() {
            "" | "1" => return Ok(default),
            "2" => {
                let path = read_line("文件路径: ")?;
                if path.is_empty() {
                    eprintln!("路径不能为空。");
                    continue;
                }
                return Ok(PathBuf::from(path));
            }
            _ => eprintln!("请输入 1 或 2。"),
        }
    }
}

fn read_line(prompt: &str) -> Result<String> {
    print!("{prompt}");
    io::stdout().flush().ok();
    let mut line = String::new();
    io::stdin().read_line(&mut line).context("读取输入失败")?;
    Ok(line.trim().to_string())
}

fn default_pish_agents_path() -> PathBuf {
    let home = home_dir().unwrap_or_else(|| PathBuf::from("."));
    let pish_home = std::env::var_os("PISH_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home.join(".pish"));
    let workspace = fs::read_to_string(pish_home.join("config.json"))
        .ok()
        .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
        .and_then(|json| {
            json.get("workspace")
                .and_then(|value| value.as_str())
                .map(str::to_string)
        })
        .map(|value| expand_tilde(&value))
        .unwrap_or_else(|| home.join("pish-workspace"));
    workspace.join("AGENTS.md")
}

fn home_dir() -> Option<PathBuf> {
    std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
}

fn expand_tilde(value: &str) -> PathBuf {
    let value = value.trim();
    if value == "~" {
        return home_dir().unwrap_or_else(|| PathBuf::from(value));
    }
    if let Some(rest) = value
        .strip_prefix("~/")
        .or_else(|| value.strip_prefix("~\\"))
    {
        return home_dir()
            .map(|home| home.join(rest))
            .unwrap_or_else(|| PathBuf::from(value));
    }
    PathBuf::from(value)
}

fn prompt_block_content(initial: &str) -> Result<String> {
    println!("当前能力块内容:");
    println!("-----");
    println!("{}", initial.trim_end());
    println!("-----");
    println!("直接回车保留当前内容；输入 - 清空；或粘贴新内容，以单独一行 . 结束。");

    let Some(first) = read_raw_line()? else {
        return Ok(initial.to_string());
    };
    if first.trim().is_empty() {
        return Ok(initial.to_string());
    }
    if first.trim() == "-" || first.trim() == "." {
        return Ok(String::new());
    }

    let mut lines = vec![first];
    loop {
        match read_raw_line()? {
            Some(line) if line.trim() == "." => break,
            Some(line) => lines.push(line),
            None => break,
        }
    }
    Ok(lines.join("\n"))
}

fn read_raw_line() -> Result<Option<String>> {
    let mut line = String::new();
    let read = io::stdin().read_line(&mut line).context("读取输入失败")?;
    if read == 0 {
        return Ok(None);
    }
    while line.ends_with('\n') || line.ends_with('\r') {
        line.pop();
    }
    Ok(Some(line))
}

fn backup_path(path: &Path) -> PathBuf {
    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| "file".to_string());
    path.with_file_name(format!("{name}.bak"))
}

fn marker_positions(text: &str, marker: &str) -> Vec<usize> {
    text.match_indices(marker).map(|(index, _)| index).collect()
}

fn extract_block(text: &str) -> Result<Option<String>> {
    let begins = marker_positions(text, BEGIN);
    let ends = marker_positions(text, END);
    match (begins.as_slice(), ends.as_slice()) {
        ([], []) => Ok(None),
        ([begin], [end]) if begin < end => Ok(Some(
            text[*begin + BEGIN.len()..*end]
                .trim_matches(['\r', '\n'])
                .to_string(),
        )),
        _ => bail!("能力块标记缺失、重复或顺序错误"),
    }
}

fn patch_block(original: &str, content: &str) -> Result<String> {
    if content.contains(BEGIN) || content.contains(END) {
        bail!("能力块内容不能包含 aic 标记");
    }
    let content = content.trim_end_matches(['\r', '\n']);
    let block = if content.is_empty() {
        format!("{BEGIN}\n{END}\n")
    } else {
        format!("{BEGIN}\n{content}\n{END}\n")
    };

    let begins = marker_positions(original, BEGIN);
    let ends = marker_positions(original, END);
    if begins.is_empty() && ends.is_empty() {
        let mut output = original.to_string();
        if !output.is_empty() {
            if !output.ends_with('\n') {
                output.push('\n');
            }
            output.push('\n');
        }
        output.push_str(&block);
        return Ok(output);
    }

    let ([begin], [end]) = (begins.as_slice(), ends.as_slice()) else {
        bail!("能力块标记缺失、重复或顺序错误");
    };
    if begin >= end {
        bail!("能力块标记顺序错误");
    }

    let mut tail = &original[*end + END.len()..];
    if let Some(stripped) = tail.strip_prefix("\r\n") {
        tail = stripped;
    } else if let Some(stripped) = tail.strip_prefix('\n') {
        tail = stripped;
    }

    let mut output = String::new();
    output.push_str(&original[..*begin]);
    output.push_str(&block);
    output.push_str(tail);
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replaces_marked_block_without_doubling_newlines() {
        let original = format!("before\n{BEGIN}\nold\n{END}\nafter\n");
        let updated = patch_block(&original, "new").unwrap();
        assert_eq!(updated, format!("before\n{BEGIN}\nnew\n{END}\nafter\n"));
        assert_eq!(extract_block(&updated).unwrap().as_deref(), Some("new"));
    }

    #[test]
    fn appends_when_block_is_absent() {
        let updated = patch_block("hello", "new").unwrap();
        assert_eq!(updated, format!("hello\n\n{BEGIN}\nnew\n{END}\n"));
    }

    #[test]
    fn duplicate_or_partial_markers_are_rejected() {
        let duplicate = format!("{BEGIN}\na\n{END}\n{BEGIN}\nb\n{END}\n");
        assert!(patch_block(&duplicate, "x").is_err());
        assert!(patch_block(BEGIN, "x").is_err());
        assert!(extract_block(END).is_err());
    }

    #[test]
    fn content_cannot_contain_markers() {
        assert!(patch_block("", BEGIN).is_err());
    }

    #[test]
    fn default_content_is_marker_free() {
        assert!(!DEFAULT_CONTENT.contains(BEGIN));
        assert!(!DEFAULT_CONTENT.contains(END));
        assert!(!DEFAULT_CONTENT.to_ascii_lowercase().contains("pish"));
    }
}

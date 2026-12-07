use crate::config::AppConfig;

pub async fn show() -> anyhow::Result<()> {
    let path = AppConfig::path()?;
    let exists = path.exists();
    let cfg = AppConfig::load()?.keenable;

    println!(
        "配置文件: {} ({})",
        path.display(),
        if exists { "已存在" } else { "不存在" }
    );
    if !exists {
        println!("（没有这个文件也能用：keyless 模式，每小时有速率上限）");
        println!("生成模板：aic config --init");
    }

    println!("[keenable]");
    match cfg.effective_api_key() {
        Some(key) => println!("  api_key: {}（来源：{}）", mask(&key), key_source()),
        None => println!("  api_key: 未设置 → keyless 模式"),
    }
    println!(
        "  base_url: {}",
        cfg.effective_base_url()
            .unwrap_or_else(|| keenable::DEFAULT_BASE_URL.to_string())
    );
    println!("  client_source: {}", cfg.effective_client_source());
    println!(
        "  timeout: {}s",
        cfg.timeout_secs
            .unwrap_or(keenable::DEFAULT_TIMEOUT.as_secs())
    );
    println!(
        "  max_retries: {}",
        cfg.max_retries.unwrap_or(keenable::DEFAULT_MAX_RETRIES)
    );
    Ok(())
}

pub async fn init(force: bool) -> anyhow::Result<()> {
    let path = AppConfig::init(force)?;
    println!("已写入模板配置: {}", path.display());
    println!("把 keenable.api_key 填进去即可（留空仍是 keyless）。");
    Ok(())
}

fn key_source() -> &'static str {
    match std::env::var("KEENABLE_API_KEY") {
        Ok(v) if !v.trim().is_empty() => "环境变量 KEENABLE_API_KEY",
        _ => "配置文件 keenable.api_key",
    }
}

fn mask(key: &str) -> String {
    let chars: Vec<char> = key.chars().collect();
    if chars.len() <= 8 {
        return "*".repeat(chars.len().max(1));
    }
    let head: String = chars[..4].iter().collect();
    let tail: String = chars[chars.len() - 4..].iter().collect();
    format!("{head}…{tail}")
}

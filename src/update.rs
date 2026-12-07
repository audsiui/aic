use anyhow::Context;
use self_update::backends::github::Update;
use self_update::update::ReleaseAsset;

const REPO_OWNER: &str = "audsiui";
const REPO_NAME: &str = "aic";
const APP: &str = "aic";

fn ensure_managed_install(force: bool) -> anyhow::Result<()> {
    if force {
        return Ok(());
    }
    let exe = std::env::current_exe().context("无法定位当前可执行文件")?;
    if is_dev_build_path(&exe) {
        anyhow::bail!(
            "当前运行的是开发构建（{}）；请使用安装器安装的 aic，或加 --force 强制更新",
            exe.display()
        );
    }
    Ok(())
}

fn is_dev_build_path(path: &std::path::Path) -> bool {
    let mut saw_target = false;
    for component in path.components() {
        let Some(text) = component.as_os_str().to_str() else {
            continue;
        };
        if text.eq_ignore_ascii_case("target") {
            saw_target = true;
        } else if saw_target && matches!(text, "debug" | "release" | "dist") {
            return true;
        }
    }
    false
}

fn archive_suffix() -> &'static str {
    if cfg!(windows) { ".zip" } else { ".tar.xz" }
}

fn expected_asset_name(target: &str) -> String {
    format!("{APP}-{target}{}", archive_suffix())
}

fn select_archive(assets: &[ReleaseAsset], target: &str) -> Option<ReleaseAsset> {
    let expected = expected_asset_name(target);
    assets
        .iter()
        .find(|asset| asset.name() == expected)
        .cloned()
}

fn bin_path_in_archive(target: &str) -> String {
    if cfg!(windows) {
        format!("{APP}{}", std::env::consts::EXE_SUFFIX)
    } else {
        format!("{APP}-{target}/{APP}")
    }
}

pub fn run(force: bool) -> anyhow::Result<()> {
    ensure_managed_install(force)?;
    let target = self_update::get_target().to_string();
    let archive_path = bin_path_in_archive(&target);
    let matcher_target = target.clone();
    let status = Update::configure()
        .repo_owner(REPO_OWNER)
        .repo_name(REPO_NAME)
        .bin_name(APP)
        .bin_path_in_archive(archive_path)
        .asset_matcher(move |assets| select_archive(assets, &matcher_target))
        .current_version(env!("CARGO_PKG_VERSION"))
        .unattended()
        .build()
        .context("构造更新器失败")?
        .update()
        .context("下载或安装更新失败")?;

    if status.is_updated() {
        println!("已更新到 {}。", status.version().trim_start_matches('v'));
    } else {
        println!("已是最新版本（{}）。", env!("CARGO_PKG_VERSION"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dev_build_paths_are_rejected() {
        assert!(is_dev_build_path(std::path::Path::new(
            "C:/work/aic/target/debug/aic.exe"
        )));
        assert!(is_dev_build_path(std::path::Path::new(
            "/work/aic/target/x86_64-unknown-linux-gnu/release/aic"
        )));
        assert!(!is_dev_build_path(std::path::Path::new(
            "/home/me/.pish/bin/aic"
        )));
    }

    #[test]
    fn archive_name_matches_cargo_dist_layout() {
        let target = self_update::get_target();
        let release = self_update::update::Release::builder()
            .version("1.0.0")
            .asset(ReleaseAsset::new(
                expected_asset_name(target),
                "https://example.com/aic-archive",
            ))
            .asset(ReleaseAsset::new(
                format!("{}.sha256", expected_asset_name(target)),
                "https://example.com/aic-archive.sha256",
            ))
            .build()
            .unwrap();
        assert_eq!(
            select_archive(release.assets(), target).unwrap().name(),
            expected_asset_name(target)
        );
    }
}

pub mod config;
pub mod fetch;
pub mod patch;
pub mod search;

use std::time::Duration;

use anyhow::Context;

use crate::config::AppConfig;

/// 用 `~/.pish/aic.json` 的 `keenable` 段建一个 keenable 客户端。
/// 一次命令里只建一次，连接池共享。
pub fn client() -> anyhow::Result<keenable::Client> {
    let keenable_cfg = AppConfig::load()?.keenable;
    keenable::Client::with_options(keenable::Options {
        api_key: keenable_cfg.effective_api_key(),
        base_url: keenable_cfg.effective_base_url(),
        client_source: Some(keenable_cfg.effective_client_source()),
        timeout: keenable_cfg.timeout_secs.map(Duration::from_secs),
        max_retries: keenable_cfg.max_retries,
        ..Default::default()
    })
    .context("初始化 Keenable 客户端失败")
}

/// 按字符（不是字节）截断，避免切坏 UTF-8。
pub fn truncate_chars(text: &str, max: usize) -> String {
    let mut out = String::new();
    for (i, ch) in text.chars().enumerate() {
        if i >= max {
            out.push('…');
            break;
        }
        out.push(ch);
    }
    out
}

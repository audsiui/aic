use std::path::{Path, PathBuf};

use anyhow::{Context, bail};
use serde::Deserialize;

/// `~/.pish/aic.json` 的顶层。aic 是个大合集：每接入一个外部服务就加一个字段，
/// 各自配置放在自己的 key 下面，互不干扰。
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AppConfig {
    #[serde(default)]
    pub keenable: KeenableConfig,
}

/// `"keenable": { ... }` 段。所有字段都可省略；环境变量优先于文件。
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KeenableConfig {
    /// API key。留空或不写 = keyless（有每小时限速）。
    #[serde(default)]
    pub api_key: Option<String>,
    /// 覆盖 API 地址，默认 https://api.keenable.ai
    #[serde(default)]
    pub base_url: Option<String>,
    /// 上报给 Keenable 的客户端名，默认 `aic <version>`
    #[serde(default)]
    pub client_source: Option<String>,
    /// 单次请求超时秒数，SDK 默认 30
    #[serde(default)]
    pub timeout_secs: Option<u64>,
    /// 重试次数，SDK 默认 2
    #[serde(default)]
    pub max_retries: Option<u32>,
}

impl AppConfig {
    /// 配置文件路径：`$AIC_CONFIG`，否则 `~/.pish/aic.json`。
    pub fn path() -> anyhow::Result<PathBuf> {
        if let Some(custom) = std::env::var_os("AIC_CONFIG") {
            return Ok(PathBuf::from(custom));
        }
        let home = home_dir().context("找不到用户主目录（USERPROFILE / HOME 都未设置）")?;
        Ok(home.join(".pish").join("aic.json"))
    }

    /// 文件不存在返回默认配置；存在但读不了或语法错就报错（不静默忽略）。
    pub fn load() -> anyhow::Result<Self> {
        let path = Self::path()?;
        Self::load_from(&path)
    }

    pub fn load_from(path: &Path) -> anyhow::Result<Self> {
        let text = match std::fs::read_to_string(path) {
            Ok(text) => text,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(err) => {
                return Err(err).with_context(|| format!("读取配置失败：{}", path.display()));
            }
        };
        if text.trim().is_empty() {
            return Ok(Self::default());
        }
        match serde_json::from_str(&text) {
            Ok(config) => Ok(config),
            Err(err) => {
                let hint = if text.contains("\"api_key\"") && !text.contains("\"keenable\"") {
                    "\n提示：这是旧版扁平格式，请改成 {\"keenable\": { ... }}"
                } else {
                    ""
                };
                bail!("配置文件 JSON 无效：{}: {}{}", path.display(), err, hint)
            }
        }
    }

    /// 写入模板配置；已存在则不覆盖（除非 force）。
    pub fn init(force: bool) -> anyhow::Result<PathBuf> {
        let path = Self::path()?;
        if path.exists() && !force {
            bail!("{} 已存在，用 --force 覆盖", path.display());
        }
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .with_context(|| format!("创建目录失败：{}", parent.display()))?;
        }
        let template = r#"{
  "keenable": {
    "api_key": "",
    "client_source": "aic"
  }
}
"#;
        std::fs::write(&path, template)
            .with_context(|| format!("写入配置失败：{}", path.display()))?;
        Ok(path)
    }
}

impl KeenableConfig {
    /// 生效的 api key：`KEENABLE_API_KEY` 优先，其次配置文件；空字符串视为未设置。
    pub fn effective_api_key(&self) -> Option<String> {
        non_empty(std::env::var("KEENABLE_API_KEY").ok())
            .or_else(|| non_empty(self.api_key.clone()))
    }

    pub fn effective_base_url(&self) -> Option<String> {
        non_empty(std::env::var("KEENABLE_API_URL").ok())
            .or_else(|| non_empty(self.base_url.clone()))
    }

    pub fn effective_client_source(&self) -> String {
        non_empty(self.client_source.clone())
            .unwrap_or_else(|| format!("aic {}", env!("CARGO_PKG_VERSION")))
    }
}

fn non_empty(value: Option<String>) -> Option<String> {
    value.filter(|v| !v.trim().is_empty())
}

fn home_dir() -> Option<PathBuf> {
    std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
}

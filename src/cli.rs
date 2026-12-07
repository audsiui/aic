use clap::{Args, Parser, Subcommand};
use std::path::PathBuf;

/// aic —— 个人 CLI 工具箱
#[derive(Debug, Parser)]
#[command(
    name = "aic",
    version,
    about = "个人 CLI 工具箱",
    propagate_version = true
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// 网络搜索，返回带正文摘录的排序结果（Keenable）
    Search(SearchArgs),
    /// 抓取网页，返回清洗后的 markdown 正文
    Fetch(FetchArgs),
    /// 查看或初始化配置文件（~/.pish/aic.json）
    Config(ConfigArgs),
    /// 替换文件中的能力说明块（默认 pish 的 AGENTS.md）
    Patch(PatchArgs),
    /// 更新到最新版本
    Update {
        /// 强制更新：忽略开发构建检查
        #[arg(long)]
        force: bool,
    },
}

#[derive(Debug, Args)]
pub struct PatchArgs {
    /// 目标文件；省略时交互选择（默认 pish 的 AGENTS.md）
    #[arg(short = 'f', long)]
    pub file: Option<PathBuf>,

    /// 直接使用这段文本作为能力块内容；省略时打开编辑器
    #[arg(long, conflicts_with = "stdin")]
    pub text: Option<String>,

    /// 从 stdin 读取能力块内容
    #[arg(long, conflicts_with = "text")]
    pub stdin: bool,
}

#[derive(Debug, Args)]
pub struct ConfigArgs {
    /// 生成模板配置；已存在时不覆盖
    #[arg(long)]
    pub init: bool,

    /// 配合 --init 覆盖已有文件
    #[arg(long)]
    pub force: bool,
}

#[derive(Debug, Args)]
pub struct SearchArgs {
    /// 查询词，多个词直接写（不用引号）
    #[arg(required = true, num_args = 1..)]
    pub query: Vec<String>,

    /// 返回条数，1-50（服务端默认 10）
    #[arg(short = 'n', long)]
    pub max_results: Option<u32>,

    /// 只搜某个域名，例如 arxiv.org
    #[arg(short = 's', long)]
    pub site: Option<String>,

    /// 检索模式：pro（更深）或 realtime（最快）
    #[arg(short = 'm', long, value_parser = ["pro", "realtime"])]
    pub mode: Option<String>,

    /// 这次搜索要解决什么问题，两三句话，会参与排序
    #[arg(short = 'o', long)]
    pub objective: Option<String>,

    /// 只要该日期（YYYY-MM-DD）之后发布的页面
    #[arg(long)]
    pub after: Option<String>,

    /// 只要该日期（YYYY-MM-DD）之前发布的页面
    #[arg(long)]
    pub before: Option<String>,

    /// 每条结果的正文摘录上限，180-10000 字符
    #[arg(long)]
    pub snippet_len: Option<u32>,

    /// 打印可直接喂给模型的编号引用块，而不是结果列表
    #[arg(long)]
    pub context: bool,

    /// 打印原始 JSON（SDK 结构体）
    #[arg(long)]
    pub json: bool,
}

#[derive(Debug, Args)]
pub struct FetchArgs {
    /// 一个或多个 URL
    #[arg(required = true, num_args = 1..)]
    pub urls: Vec<String>,

    /// 每页正文的字符上限
    #[arg(long)]
    pub max_chars: Option<u32>,

    /// 让模型针对每页回答这个问题，正文变成答案
    #[arg(long)]
    pub prompt: Option<String>,

    /// 每页最多返回多少条链接
    #[arg(long)]
    pub links: Option<u32>,

    /// 每页最多返回多少张图片
    #[arg(long)]
    pub images: Option<u32>,

    /// 缓存新鲜度：0 强制实时抓取，-1 只用缓存
    #[arg(long)]
    pub max_age_hours: Option<f64>,

    /// 打印原始 JSON
    #[arg(long)]
    pub json: bool,
}

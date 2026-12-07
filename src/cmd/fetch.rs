use anyhow::Context;

use crate::cli::FetchArgs;
use crate::cmd::client;

pub async fn run(args: FetchArgs) -> anyhow::Result<()> {
    let opts = keenable::FetchOptions {
        max_chars: args.max_chars,
        prompt: args.prompt,
        links: args.links,
        images: args.images,
        max_age_hours: args.max_age_hours,
        ..Default::default()
    };

    let client = client()?;
    let response = client
        .fetch_with(args.urls.clone(), &opts)
        .await
        .context("抓取失败")?;

    if args.json {
        println!("{}", serde_json::to_string_pretty(&response)?);
        return Ok(());
    }

    let mut failed = 0;
    for page in &response.results {
        if let Some(error) = &page.error {
            failed += 1;
            eprintln!(
                "{} 失败：{} (HTTP {})",
                page.url,
                error.message.as_deref().unwrap_or(&error.error),
                error.status
            );
            continue;
        }
        let title = if page.title.is_empty() {
            page.url.as_str()
        } else {
            &page.title
        };
        println!("# {title}");
        println!("{}", page.url);
        if page.truncated == Some(true) {
            println!("(内容已截断，原文 {} 字符)", page.total_chars.unwrap_or(0));
        }
        println!();
        println!("{}", page.content.trim());
        println!();
    }

    let ok = response.results.len() - failed;
    eprintln!("{ok} 页成功，{failed} 页失败");
    if ok == 0 {
        anyhow::bail!("没有一页抓取成功");
    }
    Ok(())
}

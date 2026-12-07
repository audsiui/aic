use anyhow::Context;

use crate::cli::SearchArgs;
use crate::cmd::{client, truncate_chars};

pub async fn run(args: SearchArgs) -> anyhow::Result<()> {
    let query = args.query.join(" ");
    let opts = keenable::SearchOptions {
        mode: args.mode,
        site: args.site,
        published_after: args.after,
        published_before: args.before,
        snippet_max_length: args.snippet_len,
        max_results: args.max_results,
        objective: args.objective,
        ..Default::default()
    };

    let client = client()?;
    let response = client
        .search_with(&query, &opts)
        .await
        .with_context(|| format!("搜索失败：{query}"))?;

    if args.json {
        println!("{}", serde_json::to_string_pretty(&response)?);
        return Ok(());
    }

    if args.context {
        print!("{}", response.to_context());
        return Ok(());
    }

    for warning in &response.warnings {
        eprintln!(
            "警告：{} {} — {}",
            warning.code, warning.path, warning.message
        );
    }

    if response.results.is_empty() {
        eprintln!("没有结果：{query}");
        return Ok(());
    }

    for (i, result) in response.results.iter().enumerate() {
        let date = result
            .published_at
            .as_deref()
            .map(|d| format!("  [{d}]"))
            .unwrap_or_default();
        println!("{}. {}{}", i + 1, result.title, date);
        println!("   {}", result.url);
        let snippet = result.snippet.trim();
        if !snippet.is_empty() {
            for line in truncate_chars(snippet, 400).lines() {
                println!("   {line}");
            }
        }
        println!();
    }

    println!(
        "{} 条结果 · mode={} · request_id={}",
        response.results.len(),
        response.mode.as_deref().unwrap_or("默认"),
        response.request_id.as_deref().unwrap_or("-")
    );
    Ok(())
}

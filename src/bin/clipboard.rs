use std::env;

use colligerenet_sdk::Client;
use serde::Deserialize;
use serde_json::json;

const APP_ID: &str = "colligere-utils.clipboard";
const LOCAL_PUBLISH_METHOD: &str = "clipboard.publish";
const LOCAL_GET_METHOD: &str = "clipboard.get";
const SERVICE: &str = "colligere.clipboard.v1";
const ACTION_SET: &str = "set";
const ACTION_GET: &str = "get";

#[derive(Debug, Deserialize)]
struct ClipboardItem {
    content: String,
    source_node_id: String,
    unix_seconds: u64,
}

fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let mut args = env::args().skip(1).collect::<Vec<_>>();
    let Some(command) = args.first().cloned() else {
        print_help();
        return Ok(());
    };
    args.remove(0);

    let mut client = Client::connect_default(APP_ID)?;

    match command.as_str() {
        "publish" => {
            let content = args.join(" ");
            if content.is_empty() {
                return Err("clipboard publish requires text".into());
            }

            let item = client
                .call::<ClipboardItem>(LOCAL_PUBLISH_METHOD, Some(json!({ "content": content })))?;
            println!("published from {}", item.source_node_id);
            println!("unix_seconds: {}", item.unix_seconds);
        }
        "get" => match client.call::<Option<ClipboardItem>>(LOCAL_GET_METHOD, None)? {
            Some(item) => {
                print_item(&item);
            }
            None => println!("clipboard is empty"),
        },
        "push" => {
            let peer = take_peer(&mut args)?;
            let content = args.join(" ");
            if content.is_empty() {
                return Err("clipboard push requires text".into());
            }

            let item = client.request_peer_service::<ClipboardItem>(
                peer,
                SERVICE,
                ACTION_SET,
                json!({ "content": content }),
            )?;
            println!("published to {}", item.source_node_id);
            println!("unix_seconds: {}", item.unix_seconds);
        }
        "pull" => {
            let peer = take_peer(&mut args)?;
            let item = client.request_peer_service::<Option<ClipboardItem>>(
                peer,
                SERVICE,
                ACTION_GET,
                json!({}),
            )?;
            match item {
                Some(item) => {
                    let _ = client.call::<ClipboardItem>(
                        LOCAL_PUBLISH_METHOD,
                        Some(json!({ "content": item.content.clone() })),
                    )?;
                    print_item(&item);
                }
                None => println!("clipboard is empty"),
            }
        }
        _ => print_help(),
    }

    Ok(())
}

fn print_help() {
    println!("clipboard commands:");
    println!("  publish <text>");
    println!("  get");
    println!("  push --peer <node-id> <text>");
    println!("  pull --peer <node-id>");
}

fn take_peer(args: &mut Vec<String>) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
    if args.first().map(String::as_str) != Some("--peer") {
        return Err("missing --peer <node-id>".into());
    }
    args.remove(0);
    if args.is_empty() {
        return Err("missing --peer value".into());
    }

    Ok(args.remove(0))
}

fn print_item(item: &ClipboardItem) {
    println!("source: {}", item.source_node_id);
    println!("unix_seconds: {}", item.unix_seconds);
    println!("{}", item.content);
}

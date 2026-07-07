use std::env;
use std::io::Write;
use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

use colligerenet_sdk::Client;
use serde::Deserialize;
use serde_json::json;

const APP_ID: &str = "colligere-utils.clipboard";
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

    match command.as_str() {
        "publish" => {
            let content = args.join(" ");
            if content.is_empty() {
                return Err("clipboard publish requires text".into());
            }

            write_system_clipboard(&content)?;
            let item = ClipboardItem {
                content,
                source_node_id: "local".to_owned(),
                unix_seconds: unix_seconds(),
            };
            println!("published from {}", item.source_node_id);
            println!("unix_seconds: {}", item.unix_seconds);
        }
        "get" => match read_system_clipboard()? {
            Some(content) => {
                let item = ClipboardItem {
                    content,
                    source_node_id: "local".to_owned(),
                    unix_seconds: unix_seconds(),
                };
                print_item(&item);
            }
            None => println!("clipboard is empty"),
        },
        "push" => {
            let mut client = Client::connect_default(APP_ID)?;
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
            let mut client = Client::connect_default(APP_ID)?;
            let peer = take_peer(&mut args)?;
            let item = client.request_peer_service::<Option<ClipboardItem>>(
                peer,
                SERVICE,
                ACTION_GET,
                json!({}),
            )?;
            match item {
                Some(item) => {
                    write_system_clipboard(&item.content)?;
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

fn unix_seconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or_default()
}

fn write_system_clipboard(content: &str) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    for command in set_commands() {
        if run_set_command(command, content).is_ok() {
            return Ok(());
        }
    }

    Err("no supported system clipboard command found".into())
}

fn read_system_clipboard() -> Result<Option<String>, Box<dyn std::error::Error + Send + Sync>> {
    for command in get_commands() {
        if let Ok(content) = run_get_command(command) {
            return Ok((!content.is_empty()).then_some(content));
        }
    }

    Ok(None)
}

fn run_set_command(
    command: ClipboardCommand<'_>,
    content: &str,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let mut child = Command::new(command.program)
        .args(command.args)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    child
        .stdin
        .as_mut()
        .ok_or("clipboard command stdin unavailable")?
        .write_all(content.as_bytes())?;
    let status = child.wait()?;

    if status.success() {
        Ok(())
    } else {
        Err(format!("clipboard command exited with {status}").into())
    }
}

fn run_get_command(
    command: ClipboardCommand<'_>,
) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
    let output = Command::new(command.program).args(command.args).output()?;
    if !output.status.success() {
        return Err(format!("clipboard command exited with {}", output.status).into());
    }

    Ok(String::from_utf8_lossy(&output.stdout)
        .trim_end()
        .to_owned())
}

struct ClipboardCommand<'a> {
    program: &'a str,
    args: &'a [&'a str],
}

#[cfg(target_os = "macos")]
fn set_commands() -> Vec<ClipboardCommand<'static>> {
    vec![ClipboardCommand {
        program: "pbcopy",
        args: &[],
    }]
}

#[cfg(target_os = "macos")]
fn get_commands() -> Vec<ClipboardCommand<'static>> {
    vec![ClipboardCommand {
        program: "pbpaste",
        args: &[],
    }]
}

#[cfg(not(target_os = "macos"))]
fn set_commands() -> Vec<ClipboardCommand<'static>> {
    vec![
        ClipboardCommand {
            program: "wl-copy",
            args: &[],
        },
        ClipboardCommand {
            program: "xclip",
            args: &["-selection", "clipboard"],
        },
        ClipboardCommand {
            program: "xsel",
            args: &["--clipboard", "--input"],
        },
    ]
}

#[cfg(not(target_os = "macos"))]
fn get_commands() -> Vec<ClipboardCommand<'static>> {
    vec![
        ClipboardCommand {
            program: "wl-paste",
            args: &["--no-newline"],
        },
        ClipboardCommand {
            program: "xclip",
            args: &["-selection", "clipboard", "-o"],
        },
        ClipboardCommand {
            program: "xsel",
            args: &["--clipboard", "--output"],
        },
    ]
}

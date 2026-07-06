use std::env;

use colligerenet_sdk::Client;

const APP_ID: &str = "colligere-utils.clipboard";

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

            let item = client.clipboard_publish(content)?;
            println!("published from {}", item.source_node_id);
            println!("unix_seconds: {}", item.unix_seconds);
        }
        "get" => match client.clipboard_get()? {
            Some(item) => {
                println!("source: {}", item.source_node_id);
                println!("unix_seconds: {}", item.unix_seconds);
                println!("{}", item.content);
            }
            None => println!("clipboard is empty"),
        },
        _ => print_help(),
    }

    Ok(())
}

fn print_help() {
    println!("clipboard commands:");
    println!("  publish <text>");
    println!("  get");
}

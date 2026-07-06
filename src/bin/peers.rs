use std::env;

use colligerenet_sdk::Client;

const APP_ID: &str = "colligere-utils.peers";

fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let mut args = env::args().skip(1).collect::<Vec<_>>();
    let command = args
        .first()
        .map(String::as_str)
        .unwrap_or("list")
        .to_owned();
    if !args.is_empty() {
        args.remove(0);
    }

    let mut client = Client::connect_default(APP_ID)?;

    match command.as_str() {
        "list" => {
            let peers = client.peers()?;
            if peers.is_empty() {
                println!("no peers");
            }
            for peer in peers {
                println!("{} {}", peer.transport, peer.node_id);
            }
        }
        "show" => {
            let node_id = args.first().ok_or("missing node-id")?;
            match client.peer(node_id)? {
                Some(peer) => {
                    println!("node: {}", peer.node_id);
                    println!("transport: {}", peer.transport);
                }
                None => println!("unknown peer: {node_id}"),
            }
        }
        "remove" => {
            let node_id = args.first().ok_or("missing node-id")?;
            if client.remove_peer(node_id)? {
                println!("removed: {node_id}");
            } else {
                println!("unknown peer: {node_id}");
            }
        }
        _ => print_help(),
    }

    Ok(())
}

fn print_help() {
    println!("peers commands:");
    println!("  list");
    println!("  show <node-id>");
    println!("  remove <node-id>");
}

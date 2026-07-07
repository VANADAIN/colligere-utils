use std::env;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use colligerenet_sdk::Client;
use serde::Deserialize;
use serde_json::json;

const APP_ID: &str = "colligere-utils.datetime-status";
const SERVICE: &str = "colligere.datetime.v1";
const ACTION_STATUS: &str = "status";

#[derive(Debug, Deserialize)]
struct DatetimeStatus {
    node_id: String,
    unix_seconds: u64,
    timezone: String,
}

fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let mut args = env::args().skip(1);
    let mut peer = None;
    let mut unix = false;

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--peer" => peer = Some(args.next().ok_or("missing --peer value")?),
            "--unix" => unix = true,
            _ => return Err(format!("unknown argument: {arg}").into()),
        }
    }

    let status = match peer {
        Some(peer) => {
            let mut client = Client::connect_default(APP_ID)?;
            client.request_peer_service::<DatetimeStatus>(
                peer,
                SERVICE,
                ACTION_STATUS,
                json!({}),
            )?
        }
        None => local_status(),
    };

    println!("node: {}", status.node_id);
    if unix {
        println!("unix_seconds: {}", status.unix_seconds);
    } else {
        println!("datetime: {}", format_unix_seconds(status.unix_seconds));
    }
    println!("timezone: {}", status.timezone);

    Ok(())
}

fn local_status() -> DatetimeStatus {
    DatetimeStatus {
        node_id: "local".to_owned(),
        unix_seconds: unix_seconds(),
        timezone: env::var("TZ").unwrap_or_else(|_| "local".to_owned()),
    }
}

fn unix_seconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or_default()
}

fn format_unix_seconds(unix_seconds: u64) -> String {
    #[cfg(target_os = "macos")]
    let output = Command::new("date")
        .args(["-r", &unix_seconds.to_string(), "+%Y-%m-%d %H:%M:%S %Z"])
        .output();

    #[cfg(not(target_os = "macos"))]
    let output = Command::new("date")
        .args(["-d", &format!("@{unix_seconds}"), "+%Y-%m-%d %H:%M:%S %Z"])
        .output();

    output
        .ok()
        .filter(|output| output.status.success())
        .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_owned())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| unix_seconds.to_string())
}

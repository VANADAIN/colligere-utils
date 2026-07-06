use colligerenet_sdk::Client;

fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let mut client = Client::connect_default()?;
    let status = client.datetime_status()?;

    println!("node: {}", status.node_id);
    println!("unix_seconds: {}", status.unix_seconds);
    println!("timezone: {}", status.timezone);

    Ok(())
}

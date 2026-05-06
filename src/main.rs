mod client;
mod message;
mod server;

use std::env;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();

    if args.contains(&"--server".to_string()) {
        server::run().await?;
    } else if args.contains(&"--client".to_string()) {
        let connect_idx = args.iter().position(|r| r == "--connect");
        if let Some(idx) = connect_idx {
            if idx + 1 < args.len() {
                let addr = &args[idx + 1];
                client::run(addr).await?;
            } else {
                eprintln!("Error: --connect requires an address (IP:PORT)");
            }
        } else {
            eprintln!("Error: --client requires --connect <IP:PORT>");
        }
    } else {
        println!("Offline Local Chat System");
        println!("Usage:");
        println!("  Server: cargo run -- --server");
        println!("  Client: cargo run -- --client --connect <IP:PORT>");
    }

    Ok(())
}

use crate::message::ChatMessage;
use std::io::{self, Write};
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    net::TcpStream,
};

pub async fn run(addr: &str) -> Result<(), Box<dyn std::error::Error>> {
    let stream = TcpStream::connect(addr).await?;
    println!("Connected to server at {}", addr);

    print!("Enter your username: ");
    io::stdout().flush()?;
    let mut username = String::new();
    io::stdin().read_line(&mut username)?;
    let username = username.trim().to_string();

    let (reader, mut writer) = stream.into_split();
    let mut reader = BufReader::new(reader);

    // Task for receiving messages
    tokio::spawn(async move {
        let mut line = String::new();
        while let Ok(n) = reader.read_line(&mut line).await {
            if n == 0 {
                println!("Disconnected from server.");
                std::process::exit(0);
            }

            if let Ok(msg) = serde_json::from_str::<ChatMessage>(&line) {
                println!("[{}]: {}", msg.username, msg.message);
            }
            line.clear();
        }
    });

    // Main loop for sending messages
    println!("Type your message and press Enter to send (Ctrl+C to quit):");
    loop {
        let mut input = String::new();
        io::stdin().read_line(&mut input)?;
        let message_text = input.trim();

        if !message_text.is_empty() {
            let msg = ChatMessage {
                username: username.clone(),
                message: message_text.to_string(),
            };
            let msg_json = serde_json::to_string(&msg)?;
            writer.write_all(format!("{}\n", msg_json).as_bytes()).await?;
            writer.flush().await?;
        }
    }
}

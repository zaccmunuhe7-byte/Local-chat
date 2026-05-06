use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    net::{TcpListener, TcpStream},
    sync::broadcast,
};

pub async fn run() -> Result<(), Box<dyn std::error::Error>> {
    let addr = "0.0.0.0:8080";
    let listener = TcpListener::bind(addr).await?;
    println!("Server listening on {}", addr);

    // Create a broadcast channel for all clients
    let (tx, _rx) = broadcast::channel::<String>(100);

    loop {
        let (stream, addr) = listener.accept().await?;
        println!("New connection: {}", addr);

        let tx = tx.clone();
        let rx = tx.subscribe();

        tokio::spawn(async move {
            if let Err(e) = handle_client(stream, tx, rx).await {
                eprintln!("Error handling client {}: {}", addr, e);
            }
            println!("Client disconnected: {}", addr);
        });
    }
}

async fn handle_client(
    mut stream: TcpStream,
    tx: broadcast::Sender<String>,
    mut rx: broadcast::Receiver<String>,
) -> Result<(), Box<dyn std::error::Error>> {
    let (reader, mut writer) = stream.split();
    let mut reader = BufReader::new(reader);
    let mut line = String::new();

    loop {
        tokio::select! {
            // Read from client
            result = reader.read_line(&mut line) => {
                if result? == 0 {
                    // EOF: Client closed connection
                    break;
                }
                
                // Broadcast the message string (JSON) to all clients
                let message_json = line.trim();
                if !message_json.is_empty() {
                    let _ = tx.send(message_json.to_string());
                }
                line.clear();
            }
            // Receive from broadcast and write to client
            result = rx.recv() => {
                match result {
                    Ok(msg) => {
                        writer.write_all(format!("{}\n", msg).as_bytes()).await?;
                        writer.flush().await?;
                    }
                    Err(broadcast::error::RecvError::Lagged(_)) => {
                        eprintln!("Client lagged behind broadcast messages");
                    }
                    Err(broadcast::error::RecvError::Closed) => {
                        break;
                    }
                }
            }
        }
    }

    Ok(())
}

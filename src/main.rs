use tokio::net::TcpListener;
use tokio::io::{AsyncBufReadExt, BufReader};


// Box<> is used to generically handle errors
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // create listening socket
    let listener = TcpListener::bind("0.0.0.0:4444").await?;
    
    loop {
        println!("Server listening");
        // Accept a new client
        let (stream, socket) = listener.accept().await?;
        println!("Client connected: {}", socket);

        tokio::spawn(async move {
            let reader = BufReader::new(stream);
            let mut lines = reader.lines();
            while let Some(line) = lines.next_line().await.unwrap() {
                println!("{}", line)
            }
        });
    }
}

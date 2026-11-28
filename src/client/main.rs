use std::sync::Arc;
use tokio::net::UdpSocket;

const SELF_ADDRESS: &str = "localhost:4444";
const SERVER_ADDRESS: &str = "localhost:3333";
#[tokio::main]
async fn main() {
    let client = Arc::new(UdpSocket::bind(SELF_ADDRESS).await.unwrap());
    let handles: Vec<_> = (0..11)
        .map(|i| {
            let client = Arc::clone(&client);
            tokio::task::spawn(async move {
                let msg = "Hello worldα";
                for (_, c) in msg.char_indices() {
                    let frame = format!("{i},{c}");
                    let n = client.send_to(frame.as_bytes(), SERVER_ADDRESS).await.unwrap();
                    println!("Sent {n} bytes: `{frame}`")
                }
            })
        })
        .collect();

    let r = futures::future::join_all(handles).await;
    println!("{}", r.len());
}

use tokio::net::UdpSocket;

const SELF_ADDRESS: &str = "localhost:0";
const SERVER_ADDRESS: &str = "localhost:3333";
#[tokio::main]
async fn main() {
    let mut handles = tokio::task::JoinSet::new();
    for i in 0..=10 {
        let client = UdpSocket::bind(SELF_ADDRESS).await.unwrap();
        let _ = client.writable().await;
        handles.spawn(async move {
            let msg = "Hello worldα";
            for (_, c) in msg.char_indices() {
                let frame = format!("{i},{c}");
                let n = client
                    .send_to(frame.as_bytes(), SERVER_ADDRESS)
                    .await
                    .unwrap();
                println!("Sent {n} bytes: `{frame}`")
            }
        });
    }

    // let r = futures::future::join_all(handles).await;
    println!("{}", handles.len());
    let mut i = 1;
    while let Some(h) = handles.join_next().await {
        match h {
            Ok(x) => println!("Task {i}: finished: {x:?}"),
            Err(x) => println!("Task {i}: error: {x:?}"),
        };
        i += 1;
    }
}

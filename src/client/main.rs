mod network;

use crate::network::Client;
use koi::core::{ColoredFieldFormatter, UdpFrame};
use tracing::{error, info};
use tracing_subscriber::fmt::format;

const SERVER_ADDRESS: &str = "localhost:3333";
#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter("debug")
        .fmt_fields(ColoredFieldFormatter::formatter())
        .init();
    multiple_conns().await;
}

async fn multiple_conns() {
    let mut handles = tokio::task::JoinSet::new();
    for i in 0..=10 {
        let client = Client::new().await;
        handles.spawn(async move {
            let msg = "Hello worldα";
            for (_, c) in msg.char_indices() {
                let frame = UdpFrame { index: i, c };
                let n = client.send_to(frame.clone()).await.unwrap();
                info!(frame = ?frame, "Sent {n} bytes")
            }
        });
    }

    // let r = futures::future::join_all(handles).await;
    info!("{}", handles.len());
    let mut i = 1;
    while let Some(h) = handles.join_next().await {
        match h {
            Ok(res) => info!(task_id = i, result = ?res ,"Task finished"),
            Err(err) => error!(task_id = i, error = ?err,"Task error"),
        };
        i += 1;
    }
}

mod network;

use crate::network::Server;
use koi::core::ColoredFieldFormatter;
use tracing::info;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter("debug")
        .fmt_fields(ColoredFieldFormatter::formatter())
        .init();
    let address = "localhost:3333";
    let server = Server::new(address).await;
    info!("Listening on `{address}`");
    loop {
        let (n, source, frame) = server
            .recv_from()
            .await
            .expect("successfully rec from client");
        info!(
            frame= ?frame,
            address = %source,
            "Got {n} bytes",
        )
    }
}

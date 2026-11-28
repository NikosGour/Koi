use tokio::net::UdpSocket;

#[tokio::main]
async fn main() {
    let address = "localhost:3333";
    let server = UdpSocket::bind(address).await.unwrap();
    println!("Listening on `{address}`");
    loop {
        let mut buf = [0_u8; 1024];

        let (n, source) = server.recv_from(&mut buf).await.unwrap();
        println!("Got {n} bytes from {source}: {}", str::from_utf8(&buf).unwrap());
    }
}

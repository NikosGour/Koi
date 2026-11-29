use koi::core::UdpFrame;
use tokio::net::UdpSocket;

#[tokio::main]
async fn main() {
    let address = "localhost:3333";
    let server = UdpSocket::bind(address).await.unwrap();
    println!("Listening on `{address}`");
    loop {
        let mut buf = [0_u8; (u16::MAX) as usize + 1];
        let (n, source) = server.recv_from(&mut buf).await.unwrap();

        let frame = UdpFrame::try_from(&buf[..]).expect("the struct to be parsed");
        println!(
            "Got {n} bytes from {source}: `{:?}`, {:?}",
            frame,
            &buf[0..n]
        )
    }
}

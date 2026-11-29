use std::io;
use tokio::net::UdpSocket;
use koi::core::UdpFrame;
use crate::SERVER_ADDRESS;

const SELF_ADDRESS: &str = "localhost:0";
pub struct Client {
    sock: UdpSocket,
}

#[allow(dead_code)]
impl Client {
    pub async fn new() -> Self {
        let sock = UdpSocket::bind(SELF_ADDRESS).await.expect("should bind");
        sock.writable().await.expect("should be writable");
        Client { sock }
    }

    pub async fn new_with_address(address: &str) -> Self {
        let sock = UdpSocket::bind(address).await.expect("should bind");
        sock.writable().await.expect("should be writable");
        Client { sock }
    }

    pub async fn new_with_sock(sock: UdpSocket) -> Self {
        sock.writable().await.expect("should be writable");
        Client { sock }
    }

    pub async fn send_to(&self, frame: UdpFrame) -> io::Result<usize>{
        let frame_b: Vec<u8> = frame.try_into().expect("frame parses into bytes");
        self.sock.send_to(&frame_b, SERVER_ADDRESS).await
    }
}

use koi::core::UdpFrame;
use std::net::SocketAddr;
use thiserror::Error;
use tokio::net::UdpSocket;

pub struct Server {
    sock: UdpSocket,
}

#[allow(dead_code)]
impl Server {
    pub async fn new(address: &str) -> Self {
        let sock = UdpSocket::bind(address).await.expect("should bind");
        Server { sock }
    }

    pub async fn new_with_sock(sock: UdpSocket) -> Self {
        Server { sock }
    }

    pub async fn recv_from(&self) -> Result<(usize, SocketAddr, UdpFrame), Error> {
        self.sock.readable().await.expect("should be readable");

        // let mut buf = [0_u8; (u16::MAX) as usize + 1];
        let mut buf = [0_u8; size_of::<UdpFrame>()];
        let (n, source) = self.sock.recv_from(&mut buf).await?;
        let frame = UdpFrame::try_from(&buf[..])?;
        Ok((n, source, frame))
    }
}
#[derive(Error, Debug)]
pub enum Error {
    #[error("failed to deserialize")]
    Deserialize(#[from] bincode::Error),
    #[error("network error")]
    IO(#[from] std::io::Error),
}

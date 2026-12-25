use std::{env, net};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};

#[tokio::main]
async fn main() {
    let mut args = env::args().skip(1);
    let listen = args.next().unwrap().parse().unwrap();
    let ssh = args.next().unwrap().parse().unwrap();
    let listener = TcpListener::bind((net::Ipv6Addr::UNSPECIFIED, listen)).await.unwrap();
    loop {
        let Ok((client, _)) = listener.accept().await else { continue; };
        tokio::spawn(async move {
            let mut client = BufReader::new(client).lines();
            while !client.next_line().await.unwrap().unwrap().is_empty() {}
            let mut ssh = TcpStream::connect((net::Ipv4Addr::LOCALHOST, ssh)).await.unwrap();
            let mut client = client.into_inner().into_inner();
            client.set_nodelay(true); ssh.set_nodelay(true);
            client.write_all(b"HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\n\r\n").await;
            tokio_splice::zero_copy_bidirectional(&mut client, &mut ssh).await;
        });
    }
}

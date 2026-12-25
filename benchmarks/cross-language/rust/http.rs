use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;

const RESPONSE: &[u8] = b"HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: 13\r\nConnection: keep-alive\r\n\r\nHello, World!";

fn serve(mut stream: TcpStream) {
    let mut input = Vec::with_capacity(1024);
    let mut chunk = [0u8; 1024];
    loop {
        match stream.read(&mut chunk) {
            Ok(0) | Err(_) => return,
            Ok(n) => input.extend_from_slice(&chunk[..n]),
        }
        while let Some(end) = input.windows(4).position(|w| w == b"\r\n\r\n") {
            input.drain(..end + 4);
            if stream.write_all(RESPONSE).is_err() { return; }
        }
    }
}

fn main() {
    let listener = TcpListener::bind("127.0.0.1:38080").expect("bind");
    for stream in listener.incoming().flatten() { thread::spawn(move || serve(stream)); }
}

//! Daku Ultra-Fast Zero-Allocation Raw TCP, UDP, and RFC 6455 WebSocket Engine
//!
//! Pure Rust, zero external crates, zero per-message heap allocations, `TCP_NODELAY`,
//! and 64KB stack buffers for maximum throughput.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream, UdpSocket};
use std::thread;

/// Raw TCP high-throughput echo/streaming server (`Daku.tcpServe(port)`).
pub fn tcp_serve(port: i64) {
    let addr = format!("127.0.0.1:{port}");
    let listener = TcpListener::bind(&addr).expect("Daku.tcpServe: failed to bind port");
    println!("Daku TCP socket server listening on {addr}");

    for stream in listener.incoming().flatten() {
        thread::spawn(move || handle_tcp(stream));
    }
}

#[inline(always)]
fn handle_tcp(mut stream: TcpStream) {
    let _ = stream.set_nodelay(true);
    let mut buf = [0u8; 65536];
    loop {
        match stream.read(&mut buf) {
            Ok(0) | Err(_) => break,
            Ok(n) => {
                if stream.write_all(&buf[..n]).is_err() {
                    break;
                }
            }
        }
    }
}

/// Raw UDP high-throughput datagram server (`Daku.udpServe(port)`).
pub fn udp_serve(port: i64) {
    let addr = format!("127.0.0.1:{port}");
    let socket = UdpSocket::bind(&addr).expect("Daku.udpServe: failed to bind port");
    println!("Daku UDP socket server listening on {addr}");

    let mut buf = [0u8; 65536];
    loop {
        if let Ok((n, src)) = socket.recv_from(&mut buf) {
            let _ = socket.send_to(&buf[..n], src);
        }
    }
}

/// RFC 6455 WebSocket high-throughput echo server (`Daku.wsServe(port)`).
/// Zero external crates (built-in SHA-1 + Base64 handshake) and zero-alloc frame handling!
pub fn ws_serve(port: i64) {
    let addr = format!("127.0.0.1:{port}");
    let listener = TcpListener::bind(&addr).expect("Daku.wsServe: failed to bind port");
    println!("Daku WebSocket server listening on ws://{addr}");

    for stream in listener.incoming().flatten() {
        thread::spawn(move || handle_ws(stream));
    }
}

fn handle_ws(mut stream: TcpStream) {
    let _ = stream.set_nodelay(true);
    let mut buf = [0u8; 65536];

    // 1. HTTP Upgrade Handshake
    let Ok(n) = stream.read(&mut buf) else {
        return;
    };
    if n == 0 {
        return;
    }
    let req = String::from_utf8_lossy(&buf[..n]);
    let mut key = None;
    for line in req.lines() {
        if line.len() > 18 && line[..18].eq_ignore_ascii_case("sec-websocket-key:") {
            key = Some(line[18..].trim().to_string());
            break;
        }
    }
    let Some(ws_key) = key else {
        return;
    };

    let accept = ws_accept_key(&ws_key);
    let handshake = format!(
        "HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: {accept}\r\n\r\n"
    );
    if stream.write_all(handshake.as_bytes()).is_err() {
        return;
    }

    // 2. Zero-Allocation RFC 6455 Frame Echo Loop
    let mut out = [0u8; 65536];
    loop {
        let Ok(n) = stream.read(&mut buf) else {
            break;
        };
        if n < 2 {
            break;
        }
        let opcode = buf[0] & 0x0F;
        if opcode == 0x8 {
            // Close frame
            break;
        }
        let masked = (buf[1] & 0x80) != 0;
        let mut payload_len = (buf[1] & 0x7F) as usize;
        let mut pos = 2usize;

        if payload_len == 126 {
            if n < 4 {
                break;
            }
            payload_len = u16::from_be_bytes([buf[2], buf[3]]) as usize;
            pos = 4;
        } else if payload_len == 127 {
            if n < 10 {
                break;
            }
            payload_len = u64::from_be_bytes([
                buf[2], buf[3], buf[4], buf[5], buf[6], buf[7], buf[8], buf[9],
            ]) as usize;
            pos = 10;
        }

        let mask = if masked {
            if n < pos + 4 {
                break;
            }
            let m = [buf[pos], buf[pos + 1], buf[pos + 2], buf[pos + 3]];
            pos += 4;
            m
        } else {
            [0; 4]
        };

        if pos + payload_len > n {
            break;
        }

        // Write unmasked server frame directly into stack `out` buffer
        let out_pos = if payload_len < 126 {
            out[0] = 0x80 | opcode;
            out[1] = payload_len as u8;
            2
        } else {
            out[0] = 0x80 | opcode;
            out[1] = 126;
            let len_bytes = (payload_len as u16).to_be_bytes();
            out[2] = len_bytes[0];
            out[3] = len_bytes[1];
            4
        };

        for i in 0..payload_len {
            out[out_pos + i] = buf[pos + i] ^ mask[i & 3];
        }

        if stream.write_all(&out[..out_pos + payload_len]).is_err() {
            break;
        }
    }
}

// --- Minimal Pure-Rust SHA-1 + Base64 for RFC 6455 WebSocket Handshake ---

fn ws_accept_key(key: &str) -> String {
    let mut input = key.as_bytes().to_vec();
    input.extend_from_slice(b"258EAFA5-E914-47DA-95CA-C5AB0DC85B11");
    let digest = sha1(&input);
    base64_encode(&digest)
}

fn sha1(data: &[u8]) -> [u8; 20] {
    let mut h: [u32; 5] = [0x67452301, 0xEFCDAB89, 0x98BADCFE, 0x10325476, 0xC3D2E1F0];
    let bit_len = (data.len() as u64) * 8;
    let mut msg = data.to_vec();
    msg.push(0x80);
    while (msg.len() % 64) != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());

    for chunk in msg.chunks_exact(64) {
        let mut w = [0u32; 80];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[i * 4],
                chunk[i * 4 + 1],
                chunk[i * 4 + 2],
                chunk[i * 4 + 3],
            ]);
        }
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }
        let [mut a, mut b, mut c, mut d, mut e] = h;
        for i in 0..80 {
            let (f, k) = match i {
                0..=19 => ((b & c) | ((!b) & d), 0x5A827999),
                20..=39 => (b ^ c ^ d, 0x6ED9EBA1),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8F1BBCDC),
                _ => (b ^ c ^ d, 0xCA62C1D6),
            };
            let temp = a
                .rotate_left(5)
                .wrapping_add(f)
                .wrapping_add(e)
                .wrapping_add(k)
                .wrapping_add(w[i]);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = temp;
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
    }

    let mut out = [0u8; 20];
    for (i, val) in h.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&val.to_be_bytes());
    }
    out
}

fn base64_encode(bytes: &[u8]) -> String {
    const TABLE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((n >> 18) & 63) as usize] as char);
        out.push(TABLE[((n >> 12) & 63) as usize] as char);
        out.push(if chunk.len() > 1 {
            TABLE[((n >> 6) & 63) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            TABLE[(n & 63) as usize] as char
        } else {
            '='
        });
    }
    out
}

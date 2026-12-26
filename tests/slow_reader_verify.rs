//! Fork only: what a client that reads slowly gets at the end of a stream.
#![cfg(feature = "daemon")]

mod support;

use serde_json::json;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Duration;
use support::{test_model, TestServer, MODEL};

fn ask(server: &TestServer, path: &str, wait: u64) -> String {
    let body = json!({
        "model": MODEL,
        "messages": [{"role": "user", "content": "Write a very long story about a ship."}],
        "temperature": 0,
        "max_tokens": 300,
        "options": {"num_predict": 300, "temperature": 0},
        "stream": true,
    })
    .to_string();
    let addr = server.base_url.trim_start_matches("http://");
    let mut socket = TcpStream::connect(addr).unwrap();
    socket
        .set_read_timeout(Some(Duration::from_secs(120)))
        .unwrap();
    write!(
        socket,
        "POST {path} HTTP/1.1\r\nHost: {addr}\r\nContent-Type: application/json\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    )
    .unwrap();
    std::thread::sleep(Duration::from_secs(wait));
    let mut reply = Vec::new();
    socket.read_to_end(&mut reply).unwrap();
    String::from_utf8_lossy(&reply).into_owned()
}

#[test]
fn slow_reader() {
    let model = test_model().expect("model");
    for batched in ["1", "0"] {
        let server = TestServer::start_with_env(&model, &[("MULLAMA_BATCHED", batched)]);
        for path in ["/v1/chat/completions", "/api/chat", "/v1/messages"] {
            for wait in [0, 25] {
                let start = std::time::Instant::now();
                let reply = ask(&server, path, wait);
                let lines: Vec<&str> = reply
                    .lines()
                    .filter(|l| l.contains('{') || l.contains("[DONE]") || l.starts_with("event: "))
                    .collect();
                println!(
                    "RESULT batched={batched} {path} wait={wait}s took={}s lines={}",
                    start.elapsed().as_secs(),
                    lines.len()
                );
                for line in lines.iter().rev().take(3).rev() {
                    println!("    {}", line.chars().take(230).collect::<String>());
                }
            }
        }
    }
}

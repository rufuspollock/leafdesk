//! A stand-in bucket for tests, here and in the desktop crate (feature `test-support`).
use super::*;
use std::collections::HashMap;
use std::io::{BufRead, BufReader};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};

/// A stand-in for an S3 bucket: PUT, GET and HEAD of whole objects, one request per connection.
/// It refuses unsigned requests and uploads whose bytes do not match the signed hash, as R2 does.
#[derive(Clone, Default)]
pub struct Bucket {
    pub objects: Arc<Mutex<HashMap<String, Vec<u8>>>>,
    pub hashes: Arc<Mutex<HashMap<String, String>>>,
    pub log: Arc<Mutex<Vec<String>>>,
}
pub fn bucket() -> (Bucket, String) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let endpoint = format!("http://{}", listener.local_addr().unwrap());
    let state = Bucket::default();
    let shared = state.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { break };
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut line = String::new();
            if reader.read_line(&mut line).unwrap_or(0) == 0 {
                continue;
            }
            let mut parts = line.split_whitespace();
            let (method, path) = (
                parts.next().unwrap().to_owned(),
                parts.next().unwrap().to_owned(),
            );
            let mut headers = HashMap::new();
            loop {
                let mut header = String::new();
                reader.read_line(&mut header).unwrap();
                let Some((name, value)) = header.trim().split_once(':') else {
                    break;
                };
                headers.insert(name.to_ascii_lowercase(), value.trim().to_owned());
            }
            let mut body = vec![
                0;
                headers
                    .get("content-length")
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(0)
            ];
            reader.read_exact(&mut body).unwrap();
            shared.log.lock().unwrap().push(format!("{method} {path}"));
            // Check the signature for real, as a bucket would, against the address as sent.
            let mut to_sign: Vec<(String, String)> =
                ["host", "x-amz-content-sha256", "x-amz-date", META]
                    .iter()
                    .filter_map(|name| Some((name.to_string(), headers.get(*name)?.clone())))
                    .collect();
            to_sign.sort();
            let plain = percent_encoding::percent_decode_str(&path)
                .decode_utf8()
                .unwrap()
                .into_owned();
            let expected = authorization(
                "key-id",
                "secret",
                "auto",
                &method,
                &plain,
                &to_sign,
                headers
                    .get("x-amz-content-sha256")
                    .map_or("", String::as_str),
            );
            let signed = headers.get("authorization") == Some(&expected);
            let meta = headers.get(META).cloned();
            let mut objects = shared.objects.lock().unwrap();
            let (status, payload): (&str, Vec<u8>) = if !signed {
                ("403 Forbidden", b"unsigned".to_vec())
            } else {
                match method.as_str() {
                    "PUT"
                        if headers.get("x-amz-content-sha256")
                            == Some(&hex(&Sha256::digest(&body))) =>
                    {
                        objects.insert(plain.clone(), body);
                        if let Some(meta) = meta {
                            shared.hashes.lock().unwrap().insert(plain.clone(), meta);
                        }
                        ("200 OK", Vec::new())
                    }
                    "PUT" => ("400 Bad Request", b"XAmzContentSHA256Mismatch".to_vec()),
                    "GET" | "HEAD" => match objects.get(&plain) {
                        Some(bytes) => ("200 OK", bytes.clone()),
                        None => ("404 Not Found", Vec::new()),
                    },
                    _ => ("405 Method Not Allowed", Vec::new()),
                }
            };
            drop(objects);
            let kept = shared
                .hashes
                .lock()
                .unwrap()
                .get(&plain)
                .map(|h| format!("{META}: {h}\r\n"))
                .unwrap_or_default();
            write!(
                stream,
                "HTTP/1.1 {status}\r\n{kept}Content-Length: {}\r\nConnection: close\r\n\r\n",
                payload.len()
            )
            .unwrap();
            if method != "HEAD" {
                stream.write_all(&payload).unwrap();
            }
        }
    });
    (state, endpoint)
}
pub fn store(endpoint: &str) -> Store {
    Store::with(
        Config {
            rclone: None,
            endpoint: endpoint.into(),
            bucket: "books".into(),
            prefix: "files/".into(),
            region: "auto".into(),
        },
        "key-id".into(),
        "secret".into(),
    )
    .unwrap()
}

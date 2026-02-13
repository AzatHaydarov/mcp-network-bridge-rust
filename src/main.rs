use serde::{Deserialize, Serialize};
use serde_json::json;
use std::io::{self, BufRead};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;
use tokio;

#[derive(Serialize, Deserialize, Debug)]
struct McpRequest {
    jsonrpc: String,
    method: String,
    params: Option<serde_json::Value>,
    id: serde_json::Value,
}

#[tokio::main]
async fn main() -> io::Result<()> {
    let stdin = io::stdin();
    let mut reader = stdin.lock().lines();

    // Основной цикл обработки запросов от Клода
    while let Some(line) = reader.next() {
        let line = line?;
        if let Ok(req) = serde_json::from_str::<McpRequest>(&line) {
            match req.method.as_str() {
                "initialize" => {
                    send_response(req.id, json!({
                        "protocolVersion": "2024-11-05",
                        "capabilities": {},
                        "serverInfo": { "name": "Rust-Network-Bridge", "version": "1.0.0" }
                    }));
                }
                "listTools" => {
                    send_response(req.id, json!({
                        "tools": [
                            {
                                "name": "scan_port",
                                "description": "Check if a specific TCP port is open on a host",
                                "inputSchema": {
                                    "type": "object",
                                    "properties": {
                                        "host": { "type": "string" },
                                        "port": { "type": "u16" }
                                    },
                                    "required": ["host", "port"]
                                }
                            },
                            {
                                "name": "ping_check",
                                "description": "Check network latency to a host",
                                "inputSchema": {
                                    "type": "object",
                                    "properties": {
                                        "host": { "type": "string" }
                                    },
                                    "required": ["host"]
                                }
                            }
                        ]
                    }));
                }
                "callTool" => {
                    let params = req.params.unwrap_or(json!({}));
                    let tool_name = params["name"].as_str().unwrap_or("");
                    let args = &params["arguments"];

                    let result = match tool_name {
                        "scan_port" => handle_port_scan(args),
                        "ping_check" => handle_ping(args),
                        _ => json!({ "error": "Tool not found" }),
                    };

                    send_response(req.id, json!({ "content": [{ "type": "text", "text": result.to_string() }] }));
                }
                _ => {}
            }
        }
    }
    Ok(())
}

fn send_response(id: serde_json::Value, result: serde_json::Value) {
    let response = json!({
        "jsonrpc": "2020-12-31",
        "id": id,
        "result": result
    });
    println!("{}", response.to_string());
}

fn handle_port_scan(args: &serde_json::Value) -> serde_json::Value {
    let host = args["host"].as_str().unwrap_or("127.0.0.1");
    let port = args["port"].as_u64().unwrap_or(80) as u16;
    let address = format!("{}:{}", host, port);

    match TcpStream::connect_timeout(&address.to_socket_addrs().unwrap().next().unwrap(), Duration::from_secs(2)) {
        Ok(_) => json!({ "status": "open", "port": port, "host": host }),
        Err(_) => json!({ "status": "closed", "port": port, "host": host }),
    }
}

fn handle_ping(args: &serde_json::Value) -> serde_json::Value {
    let host = args["host"].as_str().unwrap_or("8.8.8.8");
    let start = std::time::Instant::now();
    let address = format!("{}:80", host); // Упрощенный пинг через TCP 80

    match TcpStream::connect_timeout(&address.to_socket_addrs().unwrap().next().unwrap(), Duration::from_secs(2)) {
        Ok(_) => json!({ "status": "reachable", "latency_ms": start.elapsed().as_millis() }),
        Err(_) => json!({ "status": "unreachable", "host": host }),
    }
}
# MCP Network Bridge (Rust) 🦀🌐

A high-performance Model Context Protocol (MCP) server that empowers AI agents (like Claude) with real-time network diagnostic capabilities.

## Features
- **Port Scanning**: Check TCP ports with sub-millisecond precision.
- **Latency Monitoring**: Fast ping checks via TCP/IP.
- **System Memory Safe**: Written entirely in Rust with zero-cost abstractions.

## Tech Stack
- **Language**: Rust
- **Serialization**: Serde (JSON-RPC 2.0)
- **Runtime**: Tokio (Async/Await)

## Why Rust?
In a cluster environment with 30+ agents, every millisecond and every byte of RAM counts. This server is optimized for high-load AI automation pipelines.

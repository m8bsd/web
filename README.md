# simple-server

A tiny multi-threaded HTTP/1.1 web server written in Rust using **only the standard library**. No external crates, so it builds offline and compiles in seconds.

## Requirements

- Rust (stable). Install from <https://rustup.rs>.

## Run

```bash
cargo run --release
```

The server listens on `127.0.0.1:7878` by default. To change the address, pass it as an argument or set `ADDR`:

```bash
cargo run --release -- 0.0.0.0:8080
# or
ADDR=0.0.0.0:8080 cargo run --release
```

## Routes

| Method | Path     | Description                                        |
|--------|----------|----------------------------------------------------|
| GET    | `/`      | HTML home page                                     |
| GET    | `/hello` | Plain-text greeting, optional `?name=Foo`          |
| GET    | `/time`  | JSON with the current Unix timestamp               |
| POST   | `/echo`  | Returns the request body unchanged                 |
| any    | other    | `404 Not Found` (or `405` for a wrong method)      |

## Try it

```bash
curl http://127.0.0.1:7878/
curl "http://127.0.0.1:7878/hello?name=Ada"
curl http://127.0.0.1:7878/time
curl -X POST -d "ping" http://127.0.0.1:7878/echo
```

## How it works

- `TcpListener` accepts connections; each one is handled on its own thread.
- A minimal parser reads the request line, headers (only `Content-Length` is used) and body.
- `route()` matches on `(method, path)` and returns a `Response`.
- Every response uses `Connection: close`, so there is no keep-alive handling.
- Request bodies are capped at 1 MiB and reads time out after 10 seconds.

## Limitations

This is a learning-sized server, not production software: no TLS, no keep-alive, no chunked request bodies, and a thread per connection. For real workloads, consider a framework such as [axum](https://github.com/tokio-rs/axum) or [actix-web](https://actix.rs).

## Project layout

```
.
├── Cargo.toml
├── main.rs
└── README.md
```

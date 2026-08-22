# Codec Lab

A small encode/decode/hash playground that runs entirely in the browser. The
logic is written in Rust and compiled to WebAssembly, so nothing you type
into it ever leaves your machine — no server, no accounts, no network calls.

## What it does

- Base64 encode/decode (bidirectional, live)
- Hex encode/decode (bidirectional, live)
- URL (percent) encode/decode (bidirectional, live)
- SHA-256 and MD5 hashing
- UUID v4 generation

It's the kind of tool that's genuinely useful day to day (decoding a JWT,
checking a webhook payload, hashing a string) without pasting anything
sensitive into a random third-party website.

## Tech

- Rust core logic, unit tested with plain `cargo test`
- [`wasm-bindgen`](https://github.com/rustwasm/wasm-bindgen) bindings exposing
  the Rust functions to JavaScript
- A small vanilla JS/HTML/CSS frontend — no framework, no build step beyond
  `wasm-pack`
- Deployed as static files (no backend, no cost)

## Running locally

Build the WASM package:

```
wasm-pack build --target web --out-dir www/pkg --release
```

Then serve the `www/` directory over HTTP (it won't work opened directly as
a `file://` URL, since the page loads the `.wasm` file via fetch). Any static
file server works, e.g.:

```
cd www
python -m http.server 8080
```

Then open http://localhost:8080.

## Tests

```
cargo test
```

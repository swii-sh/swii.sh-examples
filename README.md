# swii.sh Examples

**Zero-trust ingress as a library.** Embed a [swii.sh](https://swii.sh) SDK in your app (or run `swiish share :3000`) to get a public HTTPS URL, automatic ACME TLS for your own domain, and verified end-user login at the gateway — with no public IP, no open inbound ports, and no sidecar.

See the full documentation at [swii.sh/docs](https://swii.sh/docs/).

## Why swii.sh vs. traditional tunnels?

| Capability | swii.sh | ngrok | Cloudflare Tunnel | Tailscale Funnel |
|---|---|---|---|---|
| Runs in-process as an SDK (no sidecar) | Yes (Go, TS, Python, Rust) | Go/Rust/JS/Py | Agent only | Daemon only |
| Cryptographically verified user identity in your handler | Yes (`StreamAuthorizationProof`) | Headers only | JWT header | Headers only |
| Automatic custom-domain ACME with `allowed_domains` | Yes (memory / disk / S3) | Paid SaaS | Cloudflare DNS required | `ts.net` only |
| Stateless app auth (no database lookup) | Yes (`swt1.` AEAD tokens / mTLS) | API keys | Tunnel tokens | Tailnet state |

## 30-second test with the CLI

```bash
export SWIISH_GATEWAY=edge.swii.sh:5858
export SWIISH_NETWORK_ID=my-network
export SWIISH_AUTH_TOKEN=swt1....

# Expose any local server on the swii.sh domain:
swiish share :3000 --name my-app

# Or on your own custom domain (point CNAME app.example.com -> swii.sh):
swiish share :3000 --name my-app --tls --sni app.example.com
```

## Embedded SDK examples

All four examples read the same environment variables (`SWIISH_GATEWAY`, `SWIISH_NETWORK_ID`, `SWIISH_AUTH_TOKEN`, `SWIISH_PORTAL_NAME`, and optionally `SWIISH_PORTAL_TLS_ENABLED=true` + `SWIISH_PORTAL_SNI=app.example.com`).

- **Go** ([`go-http/main.go`](go-http/main.go)) — `swiish.ListenAndServeHTTP` + `swiish.RequestIdentity(r)` via [`swii-sh/swii.sh-sdk-go`](https://github.com/swii-sh/swii.sh-sdk-go)
  ```bash
  cd go-http
  go mod init swiish-go-example
  go get github.com/swii-sh/swii.sh-sdk-go
  go run .
  ```
- **Node.js / Express** ([`node-express/server.mjs`](node-express/server.mjs)) — `startServer` + `identityMiddleware()` via [`swii-sh/swii.sh-sdk-typescript`](https://github.com/swii-sh/swii.sh-sdk-typescript) (`@swiish/sdk`)
  ```bash
  cd node-express
  npm install @swiish/sdk
  node server.mjs
  ```
- **Python / FastAPI ASGI** ([`python-fastapi/app.py`](python-fastapi/app.py)) — `serve_asgi` + `get_asgi_identity(scope)` via [`swii-sh/swii.sh-sdk-python`](https://github.com/swii-sh/swii.sh-sdk-python) (`swiish-sdk`)
  ```bash
  cd python-fastapi
  pip install swiish-sdk
  python3 app.py
  ```
- **Rust** ([`rust-http/main.rs`](rust-http/main.rs)) — `SwiishListener` + `stream.client_claim("email")` via [`swii-sh/swii.sh-sdk-rust`](https://github.com/swii-sh/swii.sh-sdk-rust) (`swiish-sdk`)

## Related open-source repositories

- [`swii-sh/swii.sh-sdk-go`](https://github.com/swii-sh/swii.sh-sdk-go) — Go SDK
- [`swii-sh/swii.sh-sdk-typescript`](https://github.com/swii-sh/swii.sh-sdk-typescript) — TypeScript / Node.js SDK
- [`swii-sh/swii.sh-sdk-python`](https://github.com/swii-sh/swii.sh-sdk-python) — Python / ASGI SDK
- [`swii-sh/swii.sh-sdk-rust`](https://github.com/swii-sh/swii.sh-sdk-rust) — Rust SDK
- [`swii-sh/swii.sh-proto`](https://github.com/swii-sh/swii.sh-proto) — Shared Protobuf definitions

## License

These examples and the `swii.sh` client SDKs are licensed under the [MIT License](LICENSE).

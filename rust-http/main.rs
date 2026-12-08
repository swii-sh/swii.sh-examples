use swiish_sdk::{Config, SwiishListener};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Reads SWIISH_GATEWAY, SWIISH_ORG (or SWIISH_NETWORK_ID), SWIISH_AUTH_TOKEN, and optional
    // SWIISH_DOMAIN (for <name>.<domain>) or SWIISH_PORTAL_TLS_ENABLED / SWIISH_PORTAL_SNI.
    // Serves at https://<name>.<org>.swii.sh (or https://<name>.<domain> when SWIISH_DOMAIN is set).
    let config = Config::builder().name("rust-demo").build();
    let listener = SwiishListener::bind(config).await?;
    println!("Listening over swiish");

    loop {
        let mut stream = listener.accept().await?;
        tokio::spawn(async move {
            let mut buf = [0u8; 4096];
            let _ = stream.read(&mut buf).await;
            let who = stream
                .client_claim("email")
                .or_else(|| stream.client_identity().map(|c| c.user_id.as_str()))
                .unwrap_or("world");
            let body = format!("Hello {who} from Rust over swiish!\n");
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                body.len(),
                body
            );
            let _ = stream.write_all(resp.as_bytes()).await;
            let _ = stream.shutdown().await;
        });
    }
}

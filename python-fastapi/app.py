import asyncio
import json
import os
from swiish_sdk import get_asgi_identity, serve_asgi


# Works directly with FastAPI (`app = FastAPI()`), Starlette, Litestar, or any ASGI 3.0 app.
async def app(scope, receive, send):
    identity = get_asgi_identity(scope)
    payload = json.dumps({
        "message": "Hello from Python ASGI over swiish!",
        "path": scope["path"],
        "user": identity.email if identity else None,
    }).encode()
    await send({
        "type": "http.response.start",
        "status": 200,
        "headers": [
            (b"content-type", b"application/json"),
            (b"content-length", str(len(payload)).encode()),
        ],
    })
    await send({"type": "http.response.body", "body": payload, "more_body": False})


async def main():
    # Reads SWIISH_GATEWAY, SWIISH_ORG (or SWIISH_NETWORK_ID), SWIISH_AUTH_TOKEN, and optional
    # SWIISH_DOMAIN (for <name>.<domain>) or SWIISH_PORTAL_TLS_ENABLED / SWIISH_PORTAL_SNI.
    # Serves at https://<name>.<org>.swii.sh (or https://<name>.<domain> when SWIISH_DOMAIN is set).
    server = await serve_asgi(
        app,
        name=os.getenv("SWIISH_PORTAL_NAME", "python-demo"),
    )
    async with server:
        print("Listening over swiish")
        await server.serve_forever()


if __name__ == "__main__":
    asyncio.run(main())

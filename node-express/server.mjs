import { startServer, identityMiddleware } from '@swiish/sdk';

const attachIdentity = identityMiddleware();

// Works with Express (`startServer(app, ...)`), Connect, or a plain request handler.
const handler = (req, res) => {
  attachIdentity(req, res, () => {
    const who = req.user?.email || req.user?.userId || 'world';
    res.writeHead(200, { 'Content-Type': 'text/plain' });
    res.end(`Hello ${who} from Node.js over swiish!\n`);
  });
};

// Reads SWIISH_GATEWAY, SWIISH_ORG (or SWIISH_NETWORK_ID), SWIISH_AUTH_TOKEN, and optional
// SWIISH_DOMAIN (for <name>.<domain>) or SWIISH_PORTAL_TLS_ENABLED / SWIISH_PORTAL_SNI.
// Serves at https://<name>.<org>.swii.sh (or https://<name>.<domain> when SWIISH_DOMAIN is set).
await startServer(handler, {
  name: process.env.SWIISH_PORTAL_NAME || 'node-demo',
});
console.log('Listening over swiish');

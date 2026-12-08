// proxy-get.js <url> <outfile> — GET via HTTP CONNECT through HTTPS_PROXY, TLS via node (OpenSSL), save body.
const http = require('http');
const tls = require('tls');
const fs = require('fs');

const [url, out] = process.argv.slice(2);
const u = new URL(url);
const proxy = process.env.HTTPS_PROXY || process.env.HTTP_PROXY;
const proxyUrl = new URL(proxy);

const req = http.request({
  host: proxyUrl.hostname,
  port: Number(proxyUrl.port || 80),
  method: 'CONNECT',
  path: `${u.hostname}:443`,
  headers: {
    Host: `${u.hostname}:443`,
    ...(proxyUrl.username ? { 'Proxy-Authorization': 'Basic ' + Buffer.from(`${decodeURIComponent(proxyUrl.username)}:${decodeURIComponent(proxyUrl.password)}`).toString('base64') } : {}),
  },
});
req.on('connect', (res, socket) => {
  if (res.statusCode !== 200) { console.error('CONNECT failed: ' + res.statusCode); process.exit(1); }
  const tlsSocket = tls.connect({ socket, servername: u.hostname, ALPNProtocols: ['http/1.1'] }, () => {
    const reqPath = (u.pathname.startsWith('/') ? u.pathname : '/' + u.pathname) + (u.search || '');
    tlsSocket.write(`GET ${reqPath} HTTP/1.1\r\nHost: ${u.hostname}\r\nUser-Agent: Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/126.0.0.0 Safari/537.36\r\nAccept: */*\r\nConnection: close\r\n\r\n`);
  });
  let raw = Buffer.alloc(0);
  tlsSocket.on('data', (d) => (raw = Buffer.concat([raw, d])));
  tlsSocket.on('end', () => {
    const idx = raw.indexOf('\r\n\r\n');
    if (idx === -1) { console.error('bad response'); process.exit(1); }
    const head = raw.slice(0, idx).toString();
    const body = raw.slice(idx + 4);
    const status = Number(head.split(' ')[1]);
    if (status !== 200) { console.error('HTTP ' + status + ': ' + head.split('\r\n')[0]); process.exit(1); }
    if (out) fs.writeFileSync(out, body);
    console.log('OK ' + status + ' ' + body.length + ' bytes');
  });
  tlsSocket.on('error', (e) => { console.error('TLS error: ' + e.message); process.exit(1); });
});
req.on('error', (e) => { console.error('proxy error: ' + e.message); process.exit(1); });
req.end();

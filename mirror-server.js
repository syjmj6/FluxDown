// mirror-server.js — 本地 crates.io 镜像（sparse http），绕开本机 cargo 的 schannel TLS 问题。
// 路由: /index/* -> https://rsproxy.cn/index/* ; /api/v1/* -> https://rsproxy.cn/api/v1/*
// 用法: node mirror-server.js [port=8099]
const http = require('http');
const tls = require('tls');
const fs = require('fs');

const PORT = Number(process.argv[2] || 8099);
const LOG = 'D:\\DSBot\\DSBot-tmp\\fluxdown-spike\\mirror.log';
function log(msg) { fs.appendFileSync(LOG, msg + '\n'); }

function fetchViaProxy(host, path, cb) {
  const proxyUrl = new URL(process.env.HTTPS_PROXY || process.env.HTTP_PROXY);
  const req = http.request({
    host: proxyUrl.hostname,
    port: Number(proxyUrl.port || 80),
    method: 'CONNECT',
    path: `${host}:443`,
    headers: {
      Host: `${host}:443`,
      'Proxy-Authorization': 'Basic ' + Buffer.from(`${decodeURIComponent(proxyUrl.username)}:${decodeURIComponent(proxyUrl.password)}`).toString('base64'),
    },
  });
  req.on('connect', (res, socket) => {
    if (res.statusCode !== 200) return cb(new Error('CONNECT ' + res.statusCode));
    const tlsSocket = tls.connect({ socket, servername: host, ALPNProtocols: ['http/1.1'] }, () => {
      tlsSocket.write(`GET ${path} HTTP/1.1\r\nHost: ${host}\r\nUser-Agent: cargo-mirror/1.0\r\nAccept: */*\r\nConnection: close\r\n\r\n`);
    });
    let raw = Buffer.alloc(0);
    tlsSocket.on('data', (d) => (raw = Buffer.concat([raw, d])));
    tlsSocket.on('end', () => {
      const idx = raw.indexOf('\r\n\r\n');
      if (idx === -1) return cb(new Error('bad response'));
      const head = raw.slice(0, idx).toString();
      const status = Number(head.split(' ')[1]);
      const ctMatch = head.match(/content-type:\s*([^\r\n]+)/i);
      const chunked = /transfer-encoding:\s*chunked/i.test(head);
      let body = raw.slice(idx + 4);
      if (chunked) {
        const parts = [];
        let p = 0;
        while (p < body.length) {
          const lineEnd = body.indexOf('\r\n', p);
          if (lineEnd === -1) break;
          const size = parseInt(body.slice(p, lineEnd).toString().split(';')[0], 16);
          if (isNaN(size) || size === 0) break;
          parts.push(body.slice(lineEnd + 2, lineEnd + 2 + size));
          p = lineEnd + 2 + size + 2;
        }
        body = Buffer.concat(parts);
      }
      cb(null, { status, body, contentType: ctMatch ? ctMatch[1] : 'application/octet-stream' });
    });
    tlsSocket.on('error', (e) => cb(e));
  });
  req.on('error', (e) => cb(e));
  req.end();
}

const server = http.createServer((req, res) => {
  const u = new URL(req.url, 'http://127.0.0.1');
  const path = u.pathname;
  let host = 'rsproxy.cn', upstreamPath = path;
  if (path === '/index/config.json') {
    // 改写 dl 指向本地，让 cargo 的下载请求也回到本服务器
    res.writeHead(200, { 'Content-Type': 'application/json' });
    res.end(JSON.stringify({ dl: 'http://127.0.0.1:8099/api/v1/crates', api: 'http://127.0.0.1:8099' }));
    return;
  }
  if (path.startsWith('/api/v1/crates/')) {
    // 下载: /api/v1/crates/{name}/{version}/download -> static.crates.io/crates/{name}/{name}-{version}.crate
    host = 'static.crates.io';
    const m = path.match(/^\/api\/v1\/crates\/([^/]+)\/([^/]+)\/download$/);
    if (!m) { res.writeHead(404); res.end('bad download path'); return; }
    upstreamPath = `/crates/${m[1]}/${m[1]}-${m[2]}.crate`;
  } else if (!path.startsWith('/index/')) {
    res.writeHead(404); res.end('not found'); return;
  }
  log('GET ' + req.url + ' -> ' + host + upstreamPath);
  fetchViaProxy(host, upstreamPath, (err, r) => {
    if (err) { log('ERR ' + err.message); res.writeHead(502); res.end(err.message); return; }
    log('  -> ' + r.status + ' ' + r.body.length + 'B');
    res.writeHead(r.status, { 'Content-Type': r.contentType });
    res.end(r.body);
  });
});
server.listen(PORT, '127.0.0.1', () => console.log('mirror on http://127.0.0.1:' + PORT));

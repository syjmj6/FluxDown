// dl-postgres.js — 经代理下载文件（流式写盘，不重复）
const http = require('http');
const tls = require('tls');
const fs = require('fs');

const url = process.argv[2];
const out = process.argv[3];
const u = new URL(url);
const proxyUrl = new URL(process.env.HTTPS_PROXY || process.env.HTTP_PROXY);

const req = http.request({
  host: proxyUrl.hostname,
  port: Number(proxyUrl.port || 80),
  method: 'CONNECT',
  path: `${u.hostname}:443`,
  headers: {
    Host: `${u.hostname}:443`,
    'Proxy-Authorization': 'Basic ' + Buffer.from(`${decodeURIComponent(proxyUrl.username)}:${decodeURIComponent(proxyUrl.password)}`).toString('base64'),
  },
});
req.on('connect', (res, socket) => {
  if (res.statusCode !== 200) { console.error('CONNECT ' + res.statusCode); process.exit(1); }
  // 断点续传：从已有文件大小续传
  let start = 0;
  try { start = fs.statSync(out).size; } catch {}
  const tlsSocket = tls.connect({ socket, servername: u.hostname, ALPNProtocols: ['http/1.1'] }, () => {
    const reqPath = (u.pathname.startsWith('/') ? u.pathname : '/' + u.pathname) + (u.search || '');
    const headers = {
      'User-Agent': 'Mozilla/5.0',
      Accept: '*/*',
      'Range': `bytes=${start}-`,
    };
    tlsSocket.write(`GET ${reqPath} HTTP/1.1\r\nHost: ${u.hostname}\r\n${Object.entries(headers).map(([k,v]) => k + ': ' + v).join('\r\n')}\r\nConnection: close\r\n\r\n`);
  });
  let buf = Buffer.alloc(0);
  let headers = null, contentLength = 0, status = 0;
  const append = start > 0;
  const file = fs.openSync(out, append ? 'a' : 'w');
  let written = start;
  tlsSocket.on('data', (d) => {
    if (headers === null) {
      buf = Buffer.concat([buf, d]);
      const idx = buf.indexOf('\r\n\r\n');
      if (idx === -1) return;
      headers = buf.slice(0, idx).toString();
      status = Number(headers.split(' ')[1]);
      const m = headers.match(/content-length:\s*(\d+)/i);
      contentLength = m ? Number(m[1]) : 0;
      const body = buf.slice(idx + 4);
      if (body.length) { fs.writeSync(file, body); written += body.length; }
      buf = Buffer.alloc(0);
    } else {
      fs.writeSync(file, d);
      written += d.length;
    }
    if (contentLength && written - start >= contentLength) {
      console.log('DONE ' + written + '/' + contentLength + 'B status=' + status);
      fs.closeSync(file);
      process.exit(0);
    }
  });
  tlsSocket.on('error', (e) => { console.error('TLS error: ' + e.message + ' at ' + written + 'B'); fs.closeSync(file); process.exit(1); });
  tlsSocket.on('end', () => {
    console.log('END ' + written + '/' + contentLength + 'B status=' + status);
    fs.closeSync(file);
    if (written < 311277532) process.exit(2); // 未完成，退出码 2 供重试
    process.exit(0);
  });
});
req.on('error', (e) => { console.error('proxy error: ' + e.message); process.exit(1); });
req.end();

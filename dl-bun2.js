// dl-bun2.js — 经代理下载（跟随重定向，递归）
const http = require('http');
const tls = require('tls');
const fs = require('fs');

const url = process.argv[2];
const out = process.argv[3];
let redirects = 0;

function fetchPage(u, file, written) {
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
    const tlsSocket = tls.connect({ socket, servername: u.hostname, ALPNProtocols: ['http/1.1'] }, () => {
      const reqPath = (u.pathname.startsWith('/') ? u.pathname : '/' + u.pathname) + (u.search || '');
      tlsSocket.write(`GET ${reqPath} HTTP/1.1\r\nHost: ${u.hostname}\r\nUser-Agent: Mozilla/5.0\r\nAccept: */*\r\nConnection: close\r\n\r\n`);
    });
    let buf = Buffer.alloc(0);
    let headers = null, contentLength = 0, status = 0;
    tlsSocket.on('data', (d) => {
      if (headers === null) {
        buf = Buffer.concat([buf, d]);
        const idx = buf.indexOf('\r\n\r\n');
        if (idx === -1) return;
        headers = buf.slice(0, idx).toString();
        status = Number(headers.split(' ')[1]);
        const loc = headers.match(/location:\s*(\S+)/i);
        const m = headers.match(/content-length:\s*(\d+)/i);
        contentLength = m ? Number(m[1]) : 0;
        if (status >= 300 && status < 400 && loc && redirects < 5) {
          redirects++;
          const next = new URL(loc[1]);
          console.log('redirect ' + status + ' -> ' + next.href);
          tlsSocket.destroy();
          fetchPage(next, file, written);
          return;
        }
        const body = buf.slice(idx + 4);
        if (body.length) { fs.writeSync(file, body, 0, body.length, written); written += body.length; }
        buf = Buffer.alloc(0);
      } else {
        fs.writeSync(file, d, 0, d.length, written);
        written += d.length;
      }
      if (contentLength && written >= contentLength) {
        console.log('DONE ' + written + '/' + contentLength + 'B status=' + status);
        fs.closeSync(file);
        process.exit(0);
      }
    });
    tlsSocket.on('error', (e) => { console.error('TLS error: ' + e.message + ' at ' + written + 'B'); fs.closeSync(file); process.exit(1); });
    tlsSocket.on('end', () => {
      console.log('END ' + written + '/' + contentLength + 'B status=' + status);
      fs.closeSync(file);
      process.exit(written > 0 ? 0 : 1);
    });
  });
  req.on('error', (e) => { console.error('proxy error: ' + e.message); process.exit(1); });
  req.end();
}

const file = fs.openSync(out, 'w');
fetchPage(new URL(url), file, 0);

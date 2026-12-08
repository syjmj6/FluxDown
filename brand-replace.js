// brand-replace.js — Sprint 2 品牌替换（大小写敏感，只动精确 "Cascade"）
// 天然安全（不匹配 Cascade 的精确大小写）：fluxdown_* crate 名、FLUXDOWN_* 环境变量、
//   fluxdown.com 域名、fluxDown 扩展目录名、fluxdown-spike 路径
// 需保护（含 Cascade 但不能改）：X-FluxDown-Token/Client/Signature 头名、NotFluxDown 枚举、
//   zerx-lab/FluxDown 上游仓库 URL
const fs = require('fs');
const path = require('path');

const root = 'D:\\DSBot\\DSBot-tmp\\fluxdown-spike';
const EXCLUDE = /[\\/](target|cargo-hom(e|s)|server[\\/]target|promotion|node_modules|\\.git)[\\/]/;

function walk(dir, out) {
  for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
    const p = path.join(dir, e.name);
    if (e.isDirectory()) walk(p, out);
    else if (/\.(rs|md|toml|json|html|yml|xml|sh|py|txt|js|ts|tsx|css)$/.test(e.name)) out.push(p);
  }
  return out;
}

const files = walk(root, []).filter(f => !EXCLUDE.test(f));
let count = 0;
const report = [];
for (const f of files) {
  const orig = fs.readFileSync(f, 'utf8');
  if (!orig.includes('Cascade')) continue;
  let s = orig;
  // 保护敏感项（占位符不含 "Cascade" 精确大小写，替换后安全）
  s = s.replace(/X-FluxDown-Token/g, '\u0001TOK\u0001');
  s = s.replace(/X-FluxDown-Client/g, '\u0001CLI\u0001');
  s = s.replace(/X-FluxDown-Signature/g, '\u0001SIG\u0001');
  s = s.replace(/NotFluxDown/g, '\u0001NOTFD\u0001');
  s = s.replace(/zerx-lab\/Cascade/g, '\u0001UPSTREAM\u0001');
  s = s.replace(/github\.com\/zerx-lab\/Cascade/g, '\u0001UPSTREAM\u0001');
  s = s.replace(/mobile\/Cascade/g, '\u0001IOSDIR\u0001');
  // 大小写敏感替换
  s = s.replace(/Cascade/g, 'Cascade');
  // 还原
  s = s.replace(/\u0001TOK\u0001/g, 'X-FluxDown-Token');
  s = s.replace(/\u0001CLI\u0001/g, 'X-FluxDown-Client');
  s = s.replace(/\u0001SIG\u0001/g, 'X-FluxDown-Signature');
  s = s.replace(/\u0001NOTFD\u0001/g, 'NotFluxDown');
  s = s.replace(/\u0001UPSTREAM\u0001/g, 'zerx-lab/FluxDown');
  s = s.replace(/\u0001IOSDIR\u0001/g, 'mobile/FluxDown');
  if (s !== orig) {
    fs.writeFileSync(f, s);
    count++;
    report.push(f.substring(root.length + 1));
  }
}
console.log('files replaced: ' + count);
report.forEach(r => console.log('  ' + r));

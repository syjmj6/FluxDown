// fix-headers.js — 清除 openssl include 目录所有 .h 里的 Template::Toolkit 占位符
const fs = require('fs');
const path = require('path');
const dir = 'D:\\DSBot\\DSBot-tmp\\fluxdown-spike\\openssl\\include\\openssl';
let fixed = 0;
for (const f of fs.readdirSync(dir)) {
  if (!f.endsWith('.h')) continue;
  const p = path.join(dir, f);
  let h = fs.readFileSync(p, 'utf8');
  const before = h;
  // autowarntext 注释块
  h = h.replace(/\{- join\("\\n \* ", @autowarntext\) -\}/g, '');
  // 任意 $config{X} 占位符：字符串型给空串，数值给 0
  h = h.replace(/\{- "\$config\{([^}]+)\}(?: \$config\{[^}]+\})?" -\}/g, (m, name) => {
    if (/version|date/i.test(name)) return '""';
    return '""';
  });
  h = h.replace(/\{- \$config\{([^}]+)\} -\}/g, '0');
  // 兜底：剩余任何 {- ... -}
  h = h.replace(/\{-[^-]*-\}/g, '');
  if (h !== before) { fs.writeFileSync(p, h); fixed++; }
}
console.log('fixed ' + fixed + ' headers');

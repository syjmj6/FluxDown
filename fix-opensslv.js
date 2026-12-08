// fix-opensslv.js — 替换 opensslv.h.in 的 Template::Toolkit 占位符（OpenSSL 3.6.3 发布版值）
const fs = require('fs');
const p = 'D:\\DSBot\\DSBot-tmp\\fluxdown-spike\\openssl\\include\\openssl\\opensslv.h';
let h = fs.readFileSync(p, 'utf8');
const subs = [
  [/\{- join\("\\n \* ", @autowarntext\) -\}/, ''],
  [/\{- \$config\{major\} -\}/g, '3'],
  [/\{- \$config\{minor\} -\}/g, '6'],
  [/\{- \$config\{patch\} -\}/g, '3'],
  [/\{- \$config\{prerelease\} -\}/g, '""'],
  [/\{- \$config\{build_metadata\} -\}/g, '""'],
  [/\{- \$config\{shlib_version\} -\}/g, '"3.6.3"'],
  [/\{- \$config\{version\} -\}/g, '"3.6.3"'],
  [/\{- \$config\{full_version\} -\}/g, '"3.6.3"'],
  [/\{- \$config\{release_date\} -\}/g, '"3 Dec 2025"'],
  [/\{- "\$config\{full_version\} \$config\{release_date\}" -\}/g, '"3.6.3 3 Dec 2025"'],
];
for (const [re, rep] of subs) h = h.replace(re, rep);
fs.writeFileSync(p, h);
console.log('remaining placeholders:', (h.match(/\{- /g) || []).length);

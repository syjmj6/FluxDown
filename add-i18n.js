// add-i18n.js — 给共享 i18n 基线追加 videoGrab* 键（en + zh）
const fs = require('fs');
const base = 'D:\\DSBot\\DSBot-tmp\\fluxdown-spike\\assets\\i18n';
const keys = {
  videoGrabTitle: 'Video site grab',
  videoGrabPlaceholder: 'Paste a video page URL (YouTube / Bilibili...)',
  videoGrabButton: 'Grab',
  videoGrabBusy: 'Grabbing...',
  videoGrabDone: 'Downloading: {title} (task {id})',
};
const zh = {
  videoGrabTitle: '视频站抓取',
  videoGrabPlaceholder: '贴视频页链接（YouTube / B 站等）',
  videoGrabButton: '抓取',
  videoGrabBusy: '抓取中...',
  videoGrabDone: '已进下载队列：{title}（任务 {id}）',
};
for (const [file, patch] of [['en.json', keys], ['zh.json', zh]]) {
  const p = `${base}\\${file}`;
  const raw = fs.readFileSync(p, 'utf8');
  // 去掉末尾 }，插入新键
  const idx = raw.lastIndexOf('}');
  const body = raw.slice(0, idx).trimEnd();
  const entries = Object.entries(patch).map(([k, v]) => `  ${JSON.stringify(k)}: ${JSON.stringify(v)}`).join(',\n');
  fs.writeFileSync(p, body + ',\n' + entries + '\n}\n');
  console.log(file + ': added ' + Object.keys(patch).length + ' keys');
}

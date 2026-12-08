// pe-exports.js <dll> <out.def> — 解析 PE DLL 的导出表，生成 dlltool 用的 .def 文件。
const fs = require('fs');

const [dllPath, defPath] = process.argv.slice(2);
const buf = fs.readFileSync(dllPath);

// DOS header
const e_lfanew = buf.readUInt32LE(0x3C);
if (buf.toString('ascii', 0, 2) !== 'MZ') { console.error('not MZ'); process.exit(1); }
// PE signature
const peSig = buf.toString('ascii', e_lfanew, e_lfanew + 4);
if (peSig !== 'PE\0\0') { console.error('not PE'); process.exit(1); }
const coff = e_lfanew + 4;
const numSections = buf.readUInt16LE(coff + 2);
const optSize = buf.readUInt16LE(coff + 16);
const opt = coff + 20;
const magic = buf.readUInt16LE(opt);
const isPE32Plus = magic === 0x20B;
// Export directory RVA 在 data directory #0（PE32/PE32+ 偏移不同）
const ddOff = opt + (isPE32Plus ? 112 : 96);
const exportRva = buf.readUInt32LE(ddOff);
const exportSize = buf.readUInt32LE(ddOff + 4);
if (!exportRva || !exportSize) { console.error('no export dir'); process.exit(1); }

// sections
const secOff = opt + optSize;
const sections = [];
for (let i = 0; i < numSections; i++) {
  const o = secOff + i * 40;
  const vsize = buf.readUInt32LE(o + 8);
  const vrva = buf.readUInt32LE(o + 12);
  const rawSize = buf.readUInt32LE(o + 16);
  const rawPtr = buf.readUInt32LE(o + 20);
  sections.push({ vsize, vrva, rawSize, rawPtr });
}
function rvaToOff(rva) {
  for (const s of sections) {
    if (rva >= s.vrva && rva < s.vrva + Math.max(s.vsize, s.rawSize)) {
      return s.rawPtr + (rva - s.vrva);
    }
  }
  return -1;
}

const expOff = rvaToOff(exportRva);
const numNames = buf.readUInt32LE(expOff + 24);
const namesRva = buf.readUInt32LE(expOff + 32);
const namesOff = rvaToOff(namesRva);
const lines = ['EXPORTS'];
for (let i = 0; i < numNames; i++) {
  const nameRva = buf.readUInt32LE(namesOff + i * 4);
  const nameOff = rvaToOff(nameRva);
  let end = nameOff;
  while (buf[end] !== 0) end++;
  lines.push(buf.toString('ascii', nameOff, end));
}
fs.writeFileSync(defPath, lines.join('\r\n') + '\r\n');
console.log('wrote ' + (numNames) + ' exports to ' + defPath);

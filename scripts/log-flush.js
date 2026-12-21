const fs = require('fs');
const p = 'app/src-tauri/src/ble.rs';
let t = fs.readFileSync(p, 'utf8');

const a = '        let Some((opcode, payload)) = split_v1(&frame) else {';
const b =
  '        eprintln!(\n            "[flush] 发 {} 字节 {}",\n            frame.len(),\n            frame\n                .iter()\n                .map(|x| format!("{x:02X}"))\n                .collect::<Vec<_>>()\n                .join(" ")\n        );\n        let Some((opcode, payload)) = split_v1(&frame) else {';
if (!t.includes(a)) throw new Error('anchor1');
t = t.replace(a, b);

const c = '            Ok(wire) => {';
const d = '            Ok(wire) => {\n                eprintln!("[flush] 0x{opcode:02X} 回 {} 字节", wire.len());';
if (!t.includes(c)) throw new Error('anchor2');
t = t.replace(c, d);

fs.writeFileSync(p, t, 'utf8');
console.log('app logging added');

const fs = require('fs');
const src = 'winble/src/lib.rs';
const lines = fs.readFileSync(src, 'utf8').split('\n');
if (lines[143].trim() !== 'pub struct Link {') throw new Error('line 144 mismatch: ' + lines[143]);
if (lines[349].trim() !== '}') throw new Error('line 350 mismatch: ' + lines[349]);
let body = fs.readFileSync('scripts/newlink.rs.txt', 'utf8').replace(/\n+$/, '').split('\n');
// 文本末尾的 `}` 关的是 impl Link；原地替换已覆盖它，改由下面显式补回缩进版本
if (body[body.length - 1].trim() === '}') body = body.slice(0, -1);
body.push('    }');
const out = lines.slice(0, 143).concat(body, lines.slice(350));
fs.writeFileSync(src, out.join('\n'), 'utf8');
console.log('replaced 207 lines ->', body.length);

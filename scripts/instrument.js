const fs = require('fs');
const p = 'winble/src/lib.rs';
let t = fs.readFileSync(p, 'utf8');
const reps = [
  [
    '    fn teardown(dev: Devices) {',
    '    fn teardown(dev: Devices) {\n        eprintln!("[winble] teardown 在线程 {:?}", std::thread::current().id());',
  ],
  [
    '                        flag.store(true, Ordering::Relaxed);',
    '                        eprintln!("[winble] 建链完成 线程 {:?}", std::thread::current().id());\n                        flag.store(true, Ordering::Relaxed);',
  ],
  [
    '    async fn write_all(write: &GattCharacteristic, data: &[u8]) -> Result<()> {',
    '    async fn write_all(write: &GattCharacteristic, data: &[u8]) -> Result<()> {\n        eprintln!("[winble] 写 {} 字节 线程 {:?}", data.len(), std::thread::current().id());',
  ],
];
for (const [a, b] of reps) {
  if (!t.includes(a)) throw new Error('missing anchor: ' + a.slice(0, 40));
  t = t.replace(a, b);
}
fs.writeFileSync(p, t, 'utf8');
console.log('instrumented');

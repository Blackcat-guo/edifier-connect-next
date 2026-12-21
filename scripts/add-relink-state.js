const fs = require('fs');

// 1) AppState 增加 relink_at（自动重建链路冷却）
let cmds = fs.readFileSync('app/src-tauri/src/commands.rs', 'utf8');
const anchor =
  '    /// 上次因锁定改回 ANC 的时间（冷却用）。\n    pub lock_at: Arc<std::sync::Mutex<Option<Instant>>>,';
if (!cmds.includes(anchor)) throw new Error('AppState anchor');
cmds = cmds.replace(
  anchor,
  anchor +
    '\n    /// 上次自动重建 BLE 链路的时间（冷却用）。\n    ///\n    /// 为什么需要它：写 `0x49`（LDAC 档位）会让耳机重配音频链路，BLE 连接随即失效\n    /// （2026-10-23 02:00 实测：写完 0x49 回包正常，之后所有写入报 0x800704C7 →\n    /// 0x80000013）。链路死了必须重建，否则界面看起来「连着」但一条命令都发不出去。\n    pub relink_at: Arc<std::sync::Mutex<Option<Instant>>>,'
);
fs.writeFileSync('app/src-tauri/src/commands.rs', cmds, 'utf8');

// 2) 构造处补字段
let lib = fs.readFileSync('app/src-tauri/src/lib.rs', 'utf8');
const ctorAnchor = '                    lock_at: Arc::new(std::sync::Mutex::new(None)),';
if (!lib.includes(ctorAnchor)) throw new Error('ctor anchor');
lib = lib.replace(
  ctorAnchor,
  ctorAnchor + '\n                    relink_at: Arc::new(std::sync::Mutex::new(None)),'
);
fs.writeFileSync('app/src-tauri/src/lib.rs', lib, 'utf8');

console.log('AppState.relink_at added');

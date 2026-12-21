// 给 Session 加「档位查询重试」：0xCC/0xD5 在真机上偶发无回包，只发一次就永远未知。
// 改动三处：结构体字段、构造函数初始化、pump 末尾补发。
import { readFileSync, writeFileSync } from 'node:fs';

const path = 'D:/Users/Documents/Object/edifierConnect/edifier-connect-next/core/src/session.rs';
let src = readFileSync(path, 'utf8');

function must(from, to) {
  if (!src.includes(from)) {
    console.error('[MISS]', from.slice(0, 70));
    process.exit(1);
  }
  src = src.replace(from, to);
}

// 1) 结构体字段
must(
  `pub struct Session<L: Link> {
    link: L,
    dialect: Dialect,
    encryption: u8,
    assembler: FrameAssembler,
    snapshot: Snapshot,
}`,
  `pub struct Session<L: Link> {
    link: L,
    dialect: Dialect,
    encryption: u8,
    assembler: FrameAssembler,
    snapshot: Snapshot,
    /// \`0xCC\` 查询的重试计数。
    ///
    /// 依据（2026-10-25 真机实测）：连上之后 \`anc_level\` 长期是 \`None\`，但
    /// \`0xC1\`（设置）的回包能拿到档位——说明设备不是不支持查询，而是**偶发不回**。
    /// 只发一次查询就会永远显示「未知」，所以给一个有上限的重试。
    anc_probe: u8,
    /// \`0xD5\` 查询的重试计数（同上，EQ 档位也会偶发无回包）。
    eq_probe: u8,
}`
);

// 2) 构造函数
must(
  `            assembler: FrameAssembler::new(),
            snapshot: Snapshot::default(),
        }`,
  `            assembler: FrameAssembler::new(),
            snapshot: Snapshot::default(),
            anc_probe: 0,
            eq_probe: 0,
        }`
);

// 3) pump 末尾补发查询
must(
  `                Err(FrameError::ChecksumMismatch { .. }) => continue, // 坏帧已丢弃，继续 drain
                Err(_) => break,
            }
        }
        updates
    }`,
  `                Err(FrameError::ChecksumMismatch { .. }) => continue, // 坏帧已丢弃，继续 drain
                Err(_) => break,
            }
        }
        self.reprobe_missing_levels();
        updates
    }

    /// 档位未知时补发查询（有上限，别把链路喂成查询风暴）。
    ///
    /// 上限取 8：泵每 300 ms 一跳，8 次≈2.4 s，够覆盖设备偶发丢一两条回包的情况；
    /// 到上限仍拿不到就不发了——持续发只会白占「一条命令一次会话」的通道，
    /// 界面继续显示「未知」并给出原因，比无限重试诚实。
    fn reprobe_missing_levels(&mut self) {
        const PROBE_MAX: u8 = 8;
        if self.snapshot.anc_level.is_none() && self.anc_probe < PROBE_MAX {
            self.anc_probe = self.anc_probe.saturating_add(1);
            let _ = self.execute(&commands::anc_query());
        }
        if self.snapshot.eq_level.is_none() && self.eq_probe < PROBE_MAX {
            self.eq_probe = self.eq_probe.saturating_add(1);
            let _ = self.execute(&commands::eq_query());
        }
    }`
);

writeFileSync(path, src, 'utf8');
console.log('session.rs 已加档位查询重试');

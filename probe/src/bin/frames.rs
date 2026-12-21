//! 打印若干查询命令在 V1/V2 方言下的原始字节（十六进制，空格分隔），
//! 供串口/Socket 等外部通道直接粘贴验证。
//! 用法：`cargo run -q -p probe --bin frames`

use edifier_core::commands as cmd;
use edifier_core::frame::{self, Dialect};

fn hex(b: &[u8]) -> String {
    b.iter()
        .map(|x| format!("{x:02X}"))
        .collect::<Vec<_>>()
        .join(" ")
}

fn main() {
    let cmds: [(&str, cmd::Command); 4] = [
        ("caps 0xD8", cmd::capabilities_query()),
        ("anc 0xCC", cmd::anc_query()),
        ("battery 0xD0", cmd::battery_query()),
        ("name 0xC9", cmd::name_query()),
    ];
    for (label, c) in cmds {
        println!("{label:<12} V1  {}", hex(&frame::encode(Dialect::V1, c.app_code, c.opcode, &c.payload, 0)));
        println!("{label:<12} V2  {}", hex(&frame::encode(Dialect::V2, c.app_code, c.opcode, &c.payload, 0)));
    }
}

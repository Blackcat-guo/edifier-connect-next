//! 真机验证 LDAC 档位读写（需求 9 的「Windows 上真的用 LDAC」前提：
//! 先确认我们能读、能改耳机侧的 LDAC 档位，再谈系统侧编解码）。
//!
//! 用法：`cargo run -q -p edifier-connect-next --bin ldac`
//! 会临时改一档再改回来，结束时恢复到进入时的档位。

use std::time::Duration;

use edifier_core::commands::parse_ldac_mode;
use edifier_core::opcodes as op;

const MAC: u64 = 0xCC14_BC1E_960E;

async fn read_mode() -> Result<Option<edifier_core::commands::LdacMode>, String> {
    let reply = winble::rfcomm::request(MAC, op::LDAC_STATE_QUERY, &[], Duration::from_millis(4000))
        .await
        .map_err(|e| e.to_string())?;
    if reply.opcode == 0 {
        return Err("回包 CRC 校验失败".into());
    }
    Ok(parse_ldac_mode(&reply.payload))
}

async fn write_mode(value: u8) -> Result<Option<edifier_core::commands::LdacMode>, String> {
    let reply = winble::rfcomm::request(MAC, op::LDAC_STATE_SET, &[value], Duration::from_millis(4000))
        .await
        .map_err(|e| e.to_string())?;
    if reply.opcode == 0 {
        return Err("回包 CRC 校验失败".into());
    }
    Ok(parse_ldac_mode(&reply.payload))
}

#[tokio::main]
async fn main() {
    let before = match read_mode().await {
        Ok(m) => m,
        Err(e) => {
            println!("[FAIL] 读 LDAC 档位失败：{e}");
            return;
        }
    };
    println!("[READ] 当前档位 = {before:?}");

    // 换到另一档，读回确认「真的写进去了」。
    let target = match before.map(|m| m.value()) {
        Some(1) => 2u8,
        _ => 1u8,
    };
    match write_mode(target).await {
        Ok(after) => println!("[WRITE] 设为 {target} → 回包档位 = {after:?}"),
        Err(e) => println!("[FAIL] 写 LDAC 档位失败：{e}"),
    }
    match read_mode().await {
        Ok(now) => {
            let ok = now.map(|m| m.value()) == Some(target);
            println!("[VERIFY] 再读 = {now:?} → {}", if ok { "写入生效" } else { "写入未生效（设备可能拒绝或需重连）" });
        }
        Err(e) => println!("[FAIL] 回读失败：{e}"),
    }

    // 恢复原档位，避免把用户的耳机留在测试状态。
    if let Some(orig) = before {
        match write_mode(orig.value()).await {
            Ok(back) => println!("[RESTORE] 恢复 {orig:?} → 回包 = {back:?}"),
            Err(e) => println!("[FAIL] 恢复失败：{e}"),
        }
        println!("[FINAL] 现在 = {:?}", read_mode().await);
    }
}



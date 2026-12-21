//! 真机冒烟：走**生产同一条代码路径**（`ble::Engine` + `ble::flush` + `edifier_core::Session`），
//! 验证「列端点 → 建链 → 首轮查询 → 解帧进快照」在真机上确实成立。
//!
//! 用法：`cargo run -q -p edifier-connect-next --bin smoke`
//! 只读命令（0xD8/0xD0/0xC9/0x48），不改设备状态。

use edifier_connect_next_lib::ble;

#[tokio::main]
async fn main() {
    let engine = ble::Engine::new().await.expect("引擎初始化");
    // 目标可用第一个参数指定（例如 `-- CC:14:BC:1E:96:0E`）；不指定时取列表里
    // 名字像 W820NB 的那台，避免在多台漫步者设备同时在册时选错。
    let wanted = std::env::args().nth(1).map(|s| s.to_uppercase());
    let list = engine.scan(1000).await.expect("列端点");
    println!("[SCAN] 找到 {} 个可连目标", list.len());
    for d in &list {
        println!("  - {} / {} / mac={:?}", d.name, d.address, d.mac);
    }
    let target = match &wanted {
        Some(w) => list.iter().find(|d| d.address.to_uppercase().contains(w)),
        None => list
            .iter()
            .find(|d| d.name.to_lowercase().contains("edif")),
    };
    let Some(target) = target.or_else(|| list.first()) else {
        println!("[ABORT] 没有可用端点：请确认耳机已与本机配对");
        return;
    };
    println!("[TARGET] {} / {}", target.name, target.address);

    let (link, dialect, encryption, model) = match engine.connect(&target.address).await {
        Ok(v) => v,
        Err(e) => {
            println!("[FAIL] 建链失败：{e}");
            return;
        }
    };
    println!("[LINK] dialect={dialect:?} encryption={encryption} model={model:?}");

    // Windows 侧 LDAC 取证（需求 9 的系统面事实）。
    let stack = edifier_connect_next_lib::audio::ldac_stack(Some(&model), target.mac.as_deref());
    println!(
        "[STACK] windows={:?} endpoint={:?}/{:?} driver={:?}/{:?} inbox={} drivers={:?}",
        stack.windows_build,
        stack.endpoint_format,
        stack.endpoint_rate,
        stack.endpoint_driver_service,
        stack.endpoint_driver_inf,
        stack.inbox_a2dp_stack,
        stack.third_party_drivers
    );

    let mut session = edifier_core::Session::new(link.clone(), dialect, encryption);
    session.initial_queries().expect("下发首轮查询");
    let ok = ble::flush(link.clone(), &mut session).await;
    let updates = session.pump();
    // 第二轮：能力位到手后补查高清档位/LDAC（需求 9 的真机证据）。
    session.capability_queries().expect("下发高清/LDAC 查询");
    let ok2 = ble::flush(link.clone(), &mut session).await;
    let updates2 = session.pump();
    println!("[FLUSH2] 成功 {ok2} 条，更新事件 {updates2:?}");
    let snap = session.snapshot();

    println!("[FLUSH] 成功 {ok} 条，更新事件 {updates:?}");
    println!("[SNAP] battery={:?} anc_group={:?} anc_level={:?}", snap.battery_percent, snap.anc_group, snap.anc_level);
    println!("[SNAP] eq={:?} hd={:?} ldac={:?}", snap.eq_level, snap.hd_codec, snap.ldac_mode);
    println!(
        "[INFO] name={:?} firmware={:?}",
        snap.device_name, snap.firmware_version
    );
    println!(
        "[GAME] state={:?} on={:?}",
        snap.game, snap.game_on
    );
    match &snap.capabilities {
        Some(c) => {
            println!(
                "[CAPS] nc_group={} eq_group={} tws={} timer_shutdown={} ldac={} lhdc={} in_ear={}",
                c.nc_group_index, c.eq_group_index, c.is_tws, c.is_support_timer_shutdown, c.is_support_ldac, c.is_support_lhdc, c.is_support_in_ear
            );
            println!(
                "[CAPS2] game={} wind_noise={} one_to_two={} name={} version={} mac={} rename={:?} tap_group={} headset_state={} scene_dolby={}",
                c.is_support_game_mode,
                c.is_support_wind_noise,
                c.is_support_one_to_two,
                c.is_support_get_name,
                c.is_support_get_version,
                c.is_support_get_mac,
                c.rename_type,
                c.tap_group_index,
                c.is_support_headset_state,
                c.scene_mode_needs_phone_dolby
            );
        }
        None => println!("[CAPS] 没拿到能力位"),
    }
}





// 一次性补丁：单实例守卫 + 托盘「重新连接」。
// 用脚本而不是手改，是因为要精确插到 pump 循环与大 match 里，手抄容易错行。
import { readFileSync, writeFileSync } from 'node:fs';

const root = 'D:/Users/Documents/Object/edifierConnect/edifier-connect-next/app/src-tauri/src/';

function patch(file, pairs) {
  const path = root + file;
  let src = readFileSync(path, 'utf8');
  for (const [anchor, insert, where = 'after'] of pairs) {
    if (!src.includes(anchor)) {
      console.error(`[SKIP] ${file}: 找不到锚点 ${JSON.stringify(anchor.slice(0, 60))}`);
      continue;
    }
    if (src.includes(insert.trim().slice(0, 40))) {
      console.log(`[OK-已有] ${file}: ${insert.trim().slice(0, 40)}`);
      continue;
    }
    src = where === 'after'
      ? src.replace(anchor, anchor + insert)
      : src.replace(anchor, insert + anchor);
    console.log(`[PATCH] ${file}: ${insert.trim().split('\n')[0].slice(0, 50)}`);
  }
  writeFileSync(path, src, 'utf8');
}

// ---- 1) lib.rs：单实例守卫函数
patch('lib.rs', [[
  '#[cfg_attr(mobile, tauri::mobile_entry_point)]\npub fn run() {',
  `/// 单实例守卫：同一台机器只允许一个进程占用耳机的控制通道。
///
/// 为什么需要：BLE/SPP 控制通道是独占的（真机实测——被本应用占用时耳机停止广播，
/// 第二个实例再连会把第一个挤掉），两个实例同时跑就表现成「BLE 老是不可用」。
///
/// 第二个实例不抢通道：写一个 \`focus.req\` 文件让第一个实例把主窗亮出来，然后自己退出。
/// 锁用文件系统排他锁（\`File::try_lock\`，标准库自带，不引依赖），进程退出由系统释放，
/// 不会留下「上次崩溃后打不开」的死锁。
#[cfg(desktop)]
fn single_instance_guard() -> Option<std::path::PathBuf> {
    let dir = std::env::var_os("APPDATA")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("com.edifier.connectnext");
    let _ = std::fs::create_dir_all(&dir);
    let file = std::fs::OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(false)
        .open(dir.join("instance.lock"))
        .ok()?;
    match file.try_lock() {
        Ok(()) => {
            // 句柄刻意不释放：锁要一直持有到进程退出（OS 回收时自动解锁）。
            std::mem::forget(file);
            Some(dir)
        }
        Err(_) => {
            let _ = std::fs::write(dir.join("focus.req"), b"1");
            None
        }
    }
}

`,
  'before',
], [
  'pub fn run() {\n    let builder = tauri::Builder::default();\n',
  `    // 已有实例在跑就让位，只请求它把主窗亮出来（见 single_instance_guard）。
    #[cfg(desktop)]
    if single_instance_guard().is_none() {
        return;
    }
`,
]]);

// ---- 2) lib.rs：pump 里处理 focus.req
patch('lib.rs', [[
  '                        tick = tick.wrapping_add(1);\n',
  `                        // 第二个实例请求把主窗亮出来（单实例守卫写下的 focus.req）。
                        if let Ok(dir) = bg.path().app_config_dir() {
                            let req = dir.join("focus.req");
                            if req.exists() {
                                let _ = std::fs::remove_file(&req);
                                let _ = crate::commands::set_window_mode(bg.clone(), "main".into());
                            }
                        }
`,
]]);

// ---- 3) commands.rs：reconnect_last
patch('commands.rs', [[
  '#[tauri::command]\npub async fn connect_device(',
  `/// 重新连上次用过的耳机（托盘「重新连接」用）。
///
/// 不新增状态：地址与 MAC 就在 \`AppState\` 里（上一次连接成功后留下的）。
/// 没连过任何设备时返回明确错误，不静默什么都不做。
#[tauri::command]
pub async fn reconnect_last(app: AppHandle) -> Result<(), String> {
    let state = app.state::<AppState>();
    let address = {
        let a = state.address.lock().await;
        a.clone()
    }
    .ok_or_else(|| String::from("还没连过任何耳机，先到主窗口搜索并连接"))?;
    let mac = {
        let m = state.mac.lock().await;
        m.clone()
    };
    connect_impl(app.clone(), &state, address, mac).await.map(|_| ())
}

#[tauri::command]
pub async fn connect_device(`,
  'before',
]]);

module.exports = {};

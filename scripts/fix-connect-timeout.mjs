// 修好 connect_impl 的超时包装：把「硬超时」接成 timeout + match，去掉上一步留下的
// 脏结构（悬空闭包 + 不存在的 connect_failure_hint）。
import { readFileSync, writeFileSync } from 'node:fs';

const path = 'D:/Users/Documents/Object/edifierConnect/edifier-connect-next/app/src-tauri/src/commands.rs';
let src = readFileSync(path, 'utf8');

const startMark = '    // 硬超时：两层传输';
const endMark = '    let link_for_flush = link.clone();';
const start = src.indexOf(startMark);
const end = src.indexOf(endMark);
if (start < 0 || end < 0 || end < start) {
  console.error('锚点没找到', start, end);
  process.exit(1);
}

const replacement = `    // 硬超时：两层传输（BLE 两轮 18s+8s，再退经典 SPP）叠加起来可能接近半分钟，
    // 加上系统层面的等待就会变成「点了连接一直转」。给用户一个明确的失败上限，
    // 比无限等待更接近可用（用户反馈第 1 条「BLE 通道老是不可用」很大程度是这个体感）。
    const CONNECT_BUDGET: std::time::Duration = std::time::Duration::from_secs(45);
    let connected = tokio::time::timeout(CONNECT_BUDGET, state.engine.connect(&address)).await;
    let (link, dialect, encryption, model) = match connected {
        Ok(result) => result.map_err(|e| {
            // 插着 USB-C 数据线时，本机型（W820NB）会把音频切到 USB、经典蓝牙链路起不来
            // （实测 RFCOMM 查询报 0x8007277C、标准 SPP 口 COM5 打开超时）。
            //
            // 但**插线时 BLE 仍然可用**（2026-10-22 19:04 / 23:30 两次实测：广播
            // CC:14:B0:1E:96:0E「EDIFIER BLE」，GATT 连上后 0xD8/0xCC/0xD0 都有回包）。
            // 所以这时的「连不上」不是「插线导致不能控」，而是「此刻没扫到耳机广播」——
            // 耳机休眠、正被别的设备占用、或刚写完 LDAC 档位正在重配音频链路都会这样。
            // 文案必须写成可操作的建议，不能再说「拔线才能控」（那是错的）。
            if crate::audio::wired_usb().is_some() {
                format!(
                    "{e}\\n已检测到 USB 有线音频端点。插线时经典蓝牙链路不可用，但蓝牙低功耗\\
                     控制通道是可用的——现在的失败原因是没扫到耳机广播（耳机休眠、被其它设备\\
                     占用、或刚切换过音频编码都需要几秒）。请点「重新搜索」；仍失败就在蓝牙\\
                     设置里确认耳机在线，或把耳机重新开机。"
                )
            } else {
                e.to_string()
            }
        })?,
        Err(_) => {
            return Err(format!(
                "连接超时（45 秒）：没扫到耳机的控制通道。常见原因：耳机没开机／已连到手机\\
                 或其它电脑／刚切换过音频编码还在重配。请把耳机开机、断开其它主机的蓝牙\\
                 后再试（{address}）。"
            ))
        }
    };
`;

src = src.slice(0, start) + replacement + src.slice(end);
writeFileSync(path, src, 'utf8');
console.log('connect_impl 超时包装已重写');

const fs = require('fs');
const p = 'app/src-tauri/src/lib.rs';
let t = fs.readFileSync(p, 'utf8');

const startMark = '                            if dead {';
const endMark = '                            }\n                        }\n                        tokio::time::sleep';
const start = t.indexOf(startMark);
if (start < 0) throw new Error('dead block start missing');
const end = t.indexOf(endMark, start);
if (end < 0) throw new Error('dead block end missing');

const replacement = `                            if dead {
                                // 先如实告诉前端断了，再尝试重连——顺序不能反，
                                // 否则界面会在「已连接」与「未连接」之间闪。
                                *guard = None;
                                bg.emit("device-disconnected", ()).ok();
                            }

                            // 自动重连：只要用户没有主动断开（\`state.address\` 仍在），
                            // 会话丢了就要一直试着恢复。
                            //
                            // 为什么必须「一直试」而不是试一次：写 \`0x49\`（LDAC 档位）会让
                            // 耳机重配音频链路并**短暂停止广播**（本机实测 02:30：立刻重连
                            // 报「没有找到该设备的漫步者 SPP 服务」，因为此时既没广播、经典
                            // 链路也没起来）。只试一次就放弃，用户看到的就是「写个 LDAC 就
                            // 彻底连不上了」。冷却 4s 重试即可自愈。
                            if guard.is_none() {
                                let addr = state.address.lock().await.clone();
                                if let Some(addr) = addr {
                                    let ready = {
                                        let mut at = state.relink_at.lock().unwrap();
                                        let ready = at
                                            .map(|t| t.elapsed() >= Duration::from_secs(4))
                                            .unwrap_or(true);
                                        if ready {
                                            *at = Some(std::time::Instant::now());
                                        }
                                        ready
                                    };
                                    if ready {
                                        match state.engine.connect(&addr).await {
                                            Ok((link, dialect, enc, name)) => {
                                                let mut fresh = edifier_core::Session::new(
                                                    link, dialect, enc,
                                                );
                                                let l = fresh.link_mut().clone();
                                                crate::ble::flush(l, &mut fresh).await;
                                                fresh.pump();
                                                *guard = Some(fresh);
                                                *state.model.lock().await = Some(name);
                                                eprintln!("[relink] 链路已恢复（{addr}）");
                                                bg.emit("state-changed", ()).ok();
                                            }
                                            Err(e) => eprintln!("[relink] 尚未恢复：{e}"),
                                        }
                                    }
                                }
                            }`;

t = t.slice(0, start) + replacement + t.slice(end);
fs.writeFileSync(p, t, 'utf8');
console.log('relink retry loop wired');

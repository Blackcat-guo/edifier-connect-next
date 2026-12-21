const fs = require('fs');
const p = 'app/src-tauri/src/lib.rs';
let t = fs.readFileSync(p, 'utf8');

const oldBlock = `                                if changed {
                                    bg.emit("state-changed", ()).ok();
                                }
                                if !s.is_connected() {
                                    *guard = None;
                                    bg.emit("device-disconnected", ()).ok();
                                }
                            }
                        }`;

const newBlock = `                                if changed {
                                    bg.emit("state-changed", ()).ok();
                                }
                                dead = !s.is_connected();
                            }

                            // 链路死了要自己重建，不能只把会话丢掉。
                            //
                            // 本机实测（2026-10-23 02:00）：写 \`0x49\`（LDAC 档位）会让耳机
                            // 重配音频链路，BLE 连接随即失效——写完回包正常，之后所有写入报
                            // 0x800704C7（已取消）→ 0x80000013（该对象已关闭）。用户看到的是
                            // 「连着但什么都点不动」。所以这里静默重连一次（冷却 5s）。
                            if dead {
                                let ready = {
                                    let mut at = state.relink_at.lock().unwrap();
                                    let ready = at
                                        .map(|t| t.elapsed() >= Duration::from_secs(5))
                                        .unwrap_or(true);
                                    if ready {
                                        *at = Some(std::time::Instant::now());
                                    }
                                    ready
                                };
                                if ready {
                                    let addr = state.address.lock().await.clone();
                                    match addr {
                                        Some(addr) => match state.engine.connect(&addr).await {
                                            Ok((link, dialect, enc, name)) => {
                                                let mut fresh = edifier_core::Session::new(
                                                    link, dialect, enc,
                                                );
                                                let l = fresh.link_mut().clone();
                                                crate::ble::flush(l, &mut fresh).await;
                                                fresh.pump();
                                                *guard = Some(fresh);
                                                *state.model.lock().await = Some(name);
                                                eprintln!("[relink] BLE 链路已重建（{}）", addr);
                                                bg.emit("state-changed", ()).ok();
                                            }
                                            Err(e) => {
                                                eprintln!("[relink] 重建失败：{e}");
                                                *guard = None;
                                                bg.emit("device-disconnected", ()).ok();
                                            }
                                        },
                                        None => {
                                            *guard = None;
                                            bg.emit("device-disconnected", ()).ok();
                                        }
                                    }
                                }
                            }
                        }`;

if (!t.includes(oldBlock)) throw new Error('pump block anchor missing');
t = t.replace(oldBlock, newBlock);

// 在会话锁外声明 dead
t = t.replace(
  '                            let mut guard = state.session.lock().await;\n                            if let Some(s) = guard.as_mut() {',
  '                            let mut guard = state.session.lock().await;\n                            let mut dead = false;\n                            if let Some(s) = guard.as_mut() {'
);

fs.writeFileSync(p, t, 'utf8');
console.log('pump relink wired');

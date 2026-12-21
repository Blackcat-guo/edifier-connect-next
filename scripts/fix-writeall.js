const fs = require('fs');
const p = 'winble/src/lib.rs';
let t = fs.readFileSync(p, 'utf8');

const start = t.indexOf('    async fn write_all(write: &GattCharacteristic, data: &[u8]) -> Result<()> {');
if (start < 0) throw new Error('write_all not found');
const endMarker = '\n    fn teardown(dev: Devices) {';
const end = t.indexOf(endMarker);
if (end < 0) throw new Error('teardown not found');

const body = `    async fn write_all(write: &GattCharacteristic, data: &[u8]) -> Result<()> {
        let buf = CryptographicBuffer::CreateFromByteArray(data)
            .map_err(|x| e(format!("构造写缓冲失败：{x}")))?;
        let op = write
            .WriteValueWithResultAsync(&buf)
            .map_err(|x| e(format!("写入失败：{x}")))?;
        // 必须等到 Completed 后调用 GetResults 把结果**取走**。
        //
        // 本机实测（2026-10-23）：只轮询 Status 就把 IAsyncOperation 丢掉，前几次写入
        // 还正常，随后开始报「操作已被取消 (0x800704C7)」并演变成「该对象已关闭
        // (0x80000013)」——所有命令都写不进设备。原因就是被丢弃的未消费异步操作会
        // 连带取消同名特征上后续的操作。
        loop {
            match op.Status() {
                Ok(AsyncStatus::Completed) => break,
                Ok(AsyncStatus::Canceled) => return Err(e("写入被取消")),
                Ok(AsyncStatus::Error) => {
                    let code = op
                        .ErrorCode()
                        .map(|c| format!("{c:?}"))
                        .unwrap_or_else(|_| "未知".into());
                    return Err(e(format!("写入出错：{code}")));
                }
                Ok(_) => tokio::time::sleep(std::time::Duration::from_millis(20)).await,
                Err(x) => return Err(e(format!("读写入状态失败：{x}"))),
            }
        }
        let res = op
            .GetResults()
            .map_err(|x| e(format!("取写入结果失败：{x}")))?;
        let status = res.Status().unwrap_or(GattCommunicationStatus::Unreachable);
        if status != GattCommunicationStatus::Success {
            return Err(e(format!("写入未成功（{status:?}）")));
        }
        Ok(())
    }

`;
t = t.slice(0, start) + body + t.slice(end);
fs.writeFileSync(p, t, 'utf8');
console.log('write_all rewritten with GetResults');

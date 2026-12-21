// 修正被「补发查询」影响的既有测试，并新增一条覆盖补发上限的测试。
import { readFileSync, writeFileSync } from 'node:fs';

const path = 'D:/Users/Documents/Object/edifierConnect/edifier-connect-next/core/src/session.rs';
let src = readFileSync(path, 'utf8');

// 1) 既有测试：断言「没有 0x91/0x48」，而不是「一帧都没写」——
//    现在 pump 会补发 0xCC/0xD5，写队列非空是正常的。
const oldFirst = `        s.capability_queries().unwrap();
        assert!(s.link_mut().written.is_empty(), "设备未声明 LDAC/LHDC 时不得发 0x91/0x48");`;
const newFirst = `        s.capability_queries().unwrap();
        // 注意：pump() 会补发 0xCC/0xD5（档位未知时的重试），所以这里断言的是
        // 「没有高清档位查询」，不是「一帧都没写」。
        let sent: Vec<u8> = s.link_mut().written.iter().map(|f| f[2]).collect();
        assert!(
            !sent.contains(&op::QUERY_HD_AUDIO_CODEC) && !sent.contains(&op::LDAC_STATE_QUERY),
            "设备未声明 LDAC/LHDC 时不得发 0x91/0x48（实际 {sent:?}）"
        );`;
if (!src.includes(oldFirst)) {
  console.error('[MISS] 第一处断言');
  process.exit(1);
}
src = src.replace(oldFirst, newFirst);

const oldSecond = `        let sent: Vec<u8> = s.link_mut().written.iter().map(|f| f[2]).collect();
        assert_eq!(sent, vec![op::QUERY_HD_AUDIO_CODEC, op::LDAC_STATE_QUERY]);`;
const newSecond = `        let sent: Vec<u8> = s.link_mut().written.iter().map(|f| f[2]).collect();
        assert!(
            sent.contains(&op::QUERY_HD_AUDIO_CODEC),
            "设备声明 LDAC 后应补发 0x91（实际 {sent:?}）"
        );
        assert!(
            sent.contains(&op::LDAC_STATE_QUERY),
            "设备声明 LDAC 后应补发 0x48（实际 {sent:?}）"
        );`;
if (!src.includes(oldSecond)) {
  console.error('[MISS] 第二处断言');
  process.exit(1);
}
src = src.replace(oldSecond, newSecond);

// 2) 新增测试：档位未知时补发查询，且有上限；拿到回包后停手。
const anchor = `    #[test]
    fn hd_codec_and_ldac_responses_update_snapshot() {`;
const added = `    #[test]
    fn missing_levels_are_reprobed_then_capped_then_stopped() {
        // 真机实测（2026-10-25）：0xCC/0xD5 会偶发不回包，档位就一直是 None。
        // 这里锁定三件事：会补发、有上限、拿到值后停手。
        let mut link = MockLink::new(true);
        let mut s = session_with(link);
        for _ in 0..3 {
            s.pump();
        }
        let anc_sent = s
            .link_mut()
            .written
            .iter()
            .filter(|f| f[2] == op::ANC_QUERY)
            .count();
        assert!(anc_sent >= 3, "档位未知时应每跳补发查询，实际 {anc_sent}");

        // 继续空转很久：不能变成查询风暴。
        for _ in 0..50 {
            s.pump();
        }
        let anc_total = s
            .link_mut()
            .written
            .iter()
            .filter(|f| f[2] == op::ANC_QUERY)
            .count();
        assert!(anc_total <= 8, "补发必须有上限（8 次），实际 {anc_total}");

        // 收到回包后不再补发。
        let mut link2 = MockLink::new(true);
        link2.push_rx(response_v1(op::ANC_QUERY, &[1]));
        link2.push_rx(response_v1(op::EQ_QUERY, &[2]));
        let mut s2 = session_with(link2);
        s2.pump();
        let before = s2.link_mut().written.len();
        for _ in 0..5 {
            s2.pump();
        }
        let after = s2.link_mut().written.len();
        assert_eq!(before, after, "档位已知后不得再补发查询");
        assert_eq!(s2.snapshot().anc_level, Some(1));
        assert_eq!(s2.snapshot().eq_level, Some(2));
    }

    #[test]
    fn hd_codec_and_ldac_responses_update_snapshot() {`;
if (!src.includes(anchor)) {
  console.error('[MISS] 新增测试锚点');
  process.exit(1);
}
src = src.replace(anchor, added);

writeFileSync(path, src, 'utf8');
console.log('测试已修正并新增补发上限测试');

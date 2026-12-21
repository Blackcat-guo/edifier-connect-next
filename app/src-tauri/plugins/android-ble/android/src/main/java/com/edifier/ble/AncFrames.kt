package com.edifier.ble

/**
 * 与耳机控制通道交互的公共帧工具。
 *
 * 帧格式与 `core/src/frame.rs` 的 V1 方言一致：`AA len opcode [payload] crc_hi crc_lo`，
 * `len = 1 + payload.size`，crc 种子 `0x2019` 逐字节回绕累加（大端写回）。
 * 抽成公共对象是因为通知栏 Tile 与桌面小组件都要拼帧/解回包，复制两份迟早不一致。
 */
internal object AncFrames {
    const val OP_ANC_QUERY = 0xCC
    const val OP_ANC_SET = 0xC1
    const val OP_BATTERY_QUERY = 0xD0

    /** 拼一条 V1 帧。 */
    fun frame(opcode: Int, payload: ByteArray = ByteArray(0)): ByteArray {
        val body = ByteArray(3 + payload.size)
        body[0] = 0xAA.toByte()
        body[1] = (1 + payload.size).toByte()
        body[2] = opcode.toByte()
        payload.copyInto(body, 3)
        var sum = 0x2019
        for (b in body) sum = (sum + (b.toInt() and 0xFF)) and 0xFFFF
        return body + byteArrayOf(((sum shr 8) and 0xFF).toByte(), (sum and 0xFF).toByte())
    }

    /**
     * 从回包缓冲里切出指定 opcode 的首字节载荷。
     *
     * 返回 null 表示还没读到完整帧；调用方按自己的截止时间循环喂数据。
     * 不校验 CRC：这里只做展示/开关，校验失败应当由 Rust 侧命令层报错，
     * 小组件没有"修数据"的能力，多一层静默丢弃只会让状态更难懂。
     */
    fun payloadByte(buffer: MutableList<Byte>, opcode: Int, index: Int = 0): Int? {
        var i = 0
        while (i + 4 < buffer.size) {
            if (buffer[i] != 0xBB.toByte()) {
                i++
                continue
            }
            val len = buffer[i + 1].toInt() and 0xFF
            val total = 2 + len + 2
            if (i + total > buffer.size) return null
            if (buffer[i + 2].toInt() and 0xFF == opcode && len > index + 1) {
                return buffer[i + 3 + index].toInt() and 0xFF
            }
            i += total
        }
        return null
    }

    /** 在 [waitMs] 内等一个指定 opcode 的回包首字节。 */
    fun queryByte(bridge: BleBridge, opcode: Int, waitMs: Long): Int? {
        if (bridge.quickWrite(frame(opcode)) != null) return null
        val deadline = System.currentTimeMillis() + waitMs
        val buffer = ArrayList<Byte>()
        while (System.currentTimeMillis() < deadline) {
            for (chunk in bridge.takeInbox()) buffer.addAll(chunk.toList())
            val value = payloadByte(buffer, opcode)
            if (value != null) return value
            try {
                Thread.sleep(60)
            } catch (e: InterruptedException) {
                Thread.currentThread().interrupt()
                return null
            }
        }
        return payloadByte(buffer, opcode)
    }
}

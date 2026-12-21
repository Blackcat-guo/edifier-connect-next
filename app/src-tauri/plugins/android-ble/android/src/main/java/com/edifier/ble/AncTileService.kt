package com.edifier.ble

import android.os.Handler
import android.os.Looper
import android.service.quicksettings.Tile
import android.service.quicksettings.TileService

/**
 * 通知栏快捷开关：一键在「降噪开 / 降噪关」之间切换。
 *
 * 为什么在 Kotlin 侧直接拼帧、而不是回调 Rust 的命令层：
 * TileService 运行在没有 Activity 的上下文档里，拿不到 Tauri 的 `Invoke` 通道，
 * 只能通过 [BleBridge.live] 复用应用已建立的那条 GATT。帧格式与工具函数见 [AncFrames]。
 */
class AncTileService : TileService() {
    private val ui = Handler(Looper.getMainLooper())

    override fun onStartListening() {
        super.onStartListening()
        render(connected = BleBridge.live()?.quickConnected() == true, level = null)
    }

    override fun onClick() {
        super.onClick()
        val bridge = BleBridge.live()
        if (bridge == null || !bridge.quickConnected()) {
            render(connected = false, level = null)
            return
        }
        // GATT 读写要等回包，不能占着 binder 线程。
        Thread {
            val result = toggle(bridge)
            ui.post { render(connected = true, level = result) }
        }.start()
    }

    /** 查当前档位 → 切到另一档。返回切换后的档位；失败返回 null。 */
    private fun toggle(bridge: BleBridge): Int? {
        val current = AncFrames.queryByte(bridge, AncFrames.OP_ANC_QUERY, waitMs = 800)
        // 本机型 ANC 组表 1=关 / 2=降噪 / 3=环境声（组 13 未确证），
        // 快捷开关只做「关 ↔ 降噪」两态，不猜测第三档。
        val next = if (current == 2) 1 else 2
        if (bridge.quickWrite(AncFrames.frame(AncFrames.OP_ANC_SET, byteArrayOf(next.toByte()))) != null) {
            return null
        }
        WidgetCache.remember(applicationContext, ancLevel = next)
        return next
    }

    private fun render(connected: Boolean, level: Int?) {
        val tile = qsTile ?: return
        tile.state = when {
            !connected -> Tile.STATE_UNAVAILABLE
            level == 1 -> Tile.STATE_INACTIVE
            else -> Tile.STATE_ACTIVE
        }
        tile.label = when {
            !connected -> "耳机未连接"
            level == null -> "降噪"
            level == 1 -> "降噪关"
            level == 2 -> "降噪开"
            else -> "环境声"
        }
        tile.contentDescription = tile.label
        tile.updateTile()
    }
}

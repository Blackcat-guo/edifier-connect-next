package com.edifier.ble

import android.app.PendingIntent
import android.appwidget.AppWidgetManager
import android.appwidget.AppWidgetProvider
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.widget.RemoteViews

/**
 * 桌面小组件（需求 11）：显示连接状态、电量与降噪档位，并提供「刷新」「降噪切换」两个按钮，
 * 整块也点得动（等价于刷新）。
 *
 * 三个刻意的选择：
 * 1. `onUpdate` 只渲染缓存值，蓝牙往返放到 `goAsync()` 的后台线程 —— 系统要求
 *    `onUpdate` 同步返回 RemoteViews，等 GATT 回包会 ANR。
 * 2. 读不到就不写缓存（见 [WidgetCache]），宁可显示「—」也不显示假数字；
 *    拿不到 [BleBridge.live] 会话时只显示「未连接」，**绝不自己 new 一条 GATT**。
 * 3. 降噪切换与通知栏 Tile 共用 [AncFrames]，避免两处帧格式漂移。
 */
class StatusWidget : AppWidgetProvider() {
    override fun onUpdate(
        context: Context,
        manager: AppWidgetManager,
        ids: IntArray,
    ) {
        val connected = isConnected()
        for (id in ids) manager.updateAppWidget(id, views(context, connected))
        refreshFromDevice(context)
    }

    override fun onReceive(context: Context, intent: Intent) {
        when (intent.action) {
            ACTION_REFRESH -> refreshFromDevice(context)
            ACTION_TOGGLE_ANC -> toggleAnc(context)
            else -> super.onReceive(context, intent)
        }
    }

    /** live 会话是否可用。null 表示应用没启动过或链路已销毁 —— 那就是「未连接」。 */
    private fun isConnected(): Boolean = BleBridge.live()?.quickConnected() == true

    /** 后台线程查一次电量/降噪，成功后刷新所有小组件实例；查不到就按已知状态重画。 */
    private fun refreshFromDevice(context: Context) {
        val bridge = BleBridge.live()
        if (bridge == null || !bridge.quickConnected()) {
            // 没有 live 会话：如实画成「未连接」，不抛错、不新建链路。
            renderAll(context)
            return
        }
        val pending = goAsync()
        Thread {
            try {
                val battery = AncFrames.queryByte(bridge, AncFrames.OP_BATTERY_QUERY, waitMs = 1_200)
                val anc = AncFrames.queryByte(bridge, AncFrames.OP_ANC_QUERY, waitMs = 600)
                // remember 对 null 逐项跳过：查不到的那一项保持上次已知值，不覆盖成 0。
                if (battery != null || anc != null) {
                    WidgetCache.remember(context, battery = battery, ancLevel = anc)
                }
            } finally {
                renderAll(context)
                pending.finish()
            }
        }.start()
    }

    /**
     * 读当前档位后切到另一档，只做「关 ↔ 降噪」两态。
     *
     * `0xCC`（降噪查询）在部分固件上不回包（本机 Windows 侧实测如此），所以查不到时退回
     * [WidgetCache] 上次已知档位；退回不了才按「开降噪」处理。否则每次点击都会变成
     * 「总是开降噪」，按钮名不副实。
     */
    private fun toggleAnc(context: Context) {
        val bridge = BleBridge.live()
        if (bridge == null || !bridge.quickConnected()) {
            renderAll(context)
            return
        }
        val pending = goAsync()
        Thread {
            try {
                val current = AncFrames.queryByte(bridge, AncFrames.OP_ANC_QUERY, waitMs = 800)
                    ?: WidgetCache.ancLevel(context)
                // 1=关 / 2=降噪 / 3=环境声（组 13 语义未确证），快捷切换只走两态。
                val next = if (current == 2) 1 else 2
                val error = bridge.quickWrite(
                    AncFrames.frame(AncFrames.OP_ANC_SET, byteArrayOf(next.toByte())),
                )
                if (error == null) WidgetCache.remember(context, ancLevel = next)
            } finally {
                renderAll(context)
                pending.finish()
            }
        }.start()
    }

    private fun renderAll(context: Context) {
        val manager = AppWidgetManager.getInstance(context)
        val component = ComponentName(context, StatusWidget::class.java)
        val connected = isConnected()
        for (id in manager.getAppWidgetIds(component)) {
            manager.updateAppWidget(id, views(context, connected))
        }
    }

    private fun views(context: Context, connected: Boolean): RemoteViews {
        val battery = WidgetCache.battery(context)
        val anc = WidgetCache.ancLevel(context)
        val line1: String
        val line2: String
        if (connected) {
            // 连接状态显式写在第一行（需求：小组件要能看到连接状态），未知电量仍写「—」。
            line1 = if (battery != null) "已连接 · 电量 $battery%" else "已连接 · 电量 —"
            line2 = WidgetCache.ancLabel(anc)
        } else {
            line1 = "未连接"
            line2 = if (battery != null || anc != null) {
                val lastBattery = battery?.let { "$it%" } ?: "电量 —"
                "上次 $lastBattery · ${WidgetCache.ancLabel(anc)}"
            } else {
                "打开应用连接耳机后查看"
            }
        }
        return RemoteViews(context.packageName, R.layout.widget_status).apply {
            setTextViewText(R.id.widget_line1, line1)
            setTextViewText(R.id.widget_line2, line2)
            // 整块可点 = 刷新（需求：「点击小组件触发一次刷新」）；两个按钮是更明确的入口。
            setOnClickPendingIntent(R.id.widget_root, pending(context, ACTION_REFRESH, 3))
            setOnClickPendingIntent(R.id.widget_refresh, pending(context, ACTION_REFRESH, 1))
            setOnClickPendingIntent(R.id.widget_toggle, pending(context, ACTION_TOGGLE_ANC, 2))
        }
    }

    private fun pending(context: Context, action: String, code: Int): PendingIntent {
        val intent = Intent(context, StatusWidget::class.java).setAction(action)
        return PendingIntent.getBroadcast(
            context,
            code,
            intent,
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )
    }

    private companion object {
        const val ACTION_REFRESH = "com.edifier.ble.WIDGET_REFRESH"
        const val ACTION_TOGGLE_ANC = "com.edifier.ble.WIDGET_TOGGLE_ANC"
    }
}

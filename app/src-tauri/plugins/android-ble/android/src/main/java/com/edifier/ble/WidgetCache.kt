package com.edifier.ble

import android.content.Context

/**
 * 桌面小组件用的极简缓存（SharedPreferences）。
 *
 * 为什么需要它：`AppWidgetProvider` 的 `onUpdate` 必须**同步**返回 RemoteViews，
 * 而查电量/降噪是毫秒级起跳的蓝牙往返。所以小组件先渲染上次已知值，
 * 真实查询在 `goAsync()` 的后台线程里做，查到再 `updateAll` 一次。
 * 缓存只写"读到过的事实"，读不到就不覆盖，避免把 0% 当成真值显示出去。
 *
 * 所有方法显式收 [Context]：小组件与 Tile 都在没有 Activity 的上下文里跑，
 * 不能像应用内代码那样从插件句柄兜到一个全局 context。
 */
internal object WidgetCache {
    private const val FILE = "edifier_widget"
    private const val KEY_BATTERY = "battery"
    private const val KEY_ANC = "anc_level"

    fun remember(ctx: Context, battery: Int? = null, ancLevel: Int? = null) {
        val editor = prefs(ctx).edit()
        if (battery != null && battery in 0..100) editor.putInt(KEY_BATTERY, battery)
        if (ancLevel != null && ancLevel in 1..3) editor.putInt(KEY_ANC, ancLevel)
        editor.apply()
    }

    fun battery(ctx: Context): Int? = read(ctx, KEY_BATTERY)?.takeIf { it in 0..100 }

    fun ancLevel(ctx: Context): Int? = read(ctx, KEY_ANC)?.takeIf { it in 1..3 }

    /**
     * 把 ANC 档位翻成中文（1=关 / 2=降噪 / 3=环境声，组 13 的完整语义未确证，
     * 见 [AncTileService] 的 toggle 注释）。小组件与通知共用，避免两处文案漂移。
     */
    fun ancLabel(anc: Int?): String = when (anc) {
        1 -> "降噪关"
        2 -> "降噪开"
        3 -> "环境声"
        else -> "降噪档位 —"
    }

    /** 通知栏两行文案：电量与降噪档位都来自缓存，未知就明说未知（不填 0）。 */
    fun summary(ctx: Context): Pair<String, String> {
        val battery = battery(ctx)
        val first = if (battery != null) "电量 $battery%" else "电量 —"
        return first to ancLabel(ancLevel(ctx))
    }

    private fun read(ctx: Context, key: String): Int? {
        val p = prefs(ctx)
        return if (p.contains(key)) p.getInt(key, -1) else null
    }

    private fun prefs(ctx: Context) =
        ctx.applicationContext.getSharedPreferences(FILE, Context.MODE_PRIVATE)
}

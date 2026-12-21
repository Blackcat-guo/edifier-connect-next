package com.edifier.ble

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Context
import android.content.Intent
import android.os.Build
import android.os.IBinder
import android.widget.RemoteViews

/**
 * 常驻通知（需求 10：通知栏切模式 + 显示采样率）。
 *
 * 为什么用常驻通知而不是只用快捷设置磁贴（Tile）：
 * 磁贴只有一行标题一行副标题，磁贴本身也**不在通知栏里**；需求写的是「通知栏切模式、
 * 显示耳机采样率」，所以主载体是通知，磁贴是补充入口。
 *
 * 三条硬规则：
 * 1. 通知里的**采样率来自系统 A2DP 端点**（见 [SysAudio]），不是猜的「此刻正在放什么」；
 * 2. 电量/降噪档位来自 [WidgetCache] 的已知事实，读不到就写「—」，不填 0；
 * 3. 所有控制动作都在后台线程做（GATT 往返是毫秒级，不能占 binder 线程）。
 */
class StatusNotificationService : Service() {
    override fun onBind(intent: Intent?): IBinder? = null

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        when (intent?.action) {
            ACTION_STOP -> {
                stopForeground(STOP_FOREGROUND_REMOVE)
                stopSelf()
                return START_NOT_STICKY
            }
            ACTION_ANC -> {
                val level = intent.getIntExtra(EXTRA_LEVEL, 0)
                if (level > 0) applyAnc(level)
                refresh()
            }
            ACTION_REFRESH -> refresh()
            else -> {
                ensureChannel()
                startForeground(NOTIFICATION_ID, buildNotification())
                refresh()
            }
        }
        return START_STICKY
    }

    override fun onDestroy() {
        stopForeground(STOP_FOREGROUND_REMOVE)
        super.onDestroy()
    }

    /** 后台线程查一次电量与降噪，然后重建通知。 */
    private fun refresh() {
        val bridge = BleBridge.live()
        if (bridge != null && bridge.quickConnected()) {
            Thread {
                try {
                    val battery = AncFrames.queryByte(bridge, AncFrames.OP_BATTERY_QUERY, waitMs = 1_200)
                    if (battery != null) WidgetCache.remember(applicationContext, battery = battery)
                    AncFrames.queryByte(bridge, AncFrames.OP_ANC_QUERY, waitMs = 800)?.let {
                        WidgetCache.remember(applicationContext, ancLevel = it)
                    }
                } finally {
                    post()
                }
            }.start()
        } else {
            post()
        }
    }

    private fun post() {
        val manager = getSystemService(NotificationManager::class.java) ?: return
        manager.notify(NOTIFICATION_ID, buildNotification())
    }

    private fun ensureChannel() {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.O) return
        val manager = getSystemService(NotificationManager::class.java) ?: return
        if (manager.getNotificationChannel(CHANNEL_ID) != null) return
        val channel = NotificationChannel(
            CHANNEL_ID,
            "耳机状态",
            NotificationManager.IMPORTANCE_LOW,
        ).apply {
            description = "显示耳机电量、降噪档位与采样率，并可快速切换降噪"
            setShowBadge(false)
        }
        manager.createNotificationChannel(channel)
    }

    private fun buildNotification(): Notification {
        val (line1, line2) = WidgetCache.summary(applicationContext)
        val rate = SysAudio.sampleRateLabel(applicationContext)

        val view = RemoteViews(packageName, R.layout.notification_status).apply {
            setTextViewText(R.id.notif_title, line1)
            setTextViewText(
                R.id.notif_text,
                buildString {
                    append(line2)
                    append(" · 采样率 ")
                    // 端点读不到就明说「未知」，不要写 0 或猜一个。
                    append(rate ?: "未知")
                },
            )
            setOnClickPendingIntent(R.id.notif_action_1, action(ACTION_ANC, 1, 1))
            setOnClickPendingIntent(R.id.notif_action_2, action(ACTION_ANC, 2, 2))
            setOnClickPendingIntent(R.id.notif_action_3, action(ACTION_ANC, 3, 3))
            setOnClickPendingIntent(R.id.notif_refresh, action(ACTION_REFRESH, 0, 4))
        }

        val builder = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            Notification.Builder(this, CHANNEL_ID)
        } else {
            @Suppress("DEPRECATION")
            Notification.Builder(this)
        }
        builder
            .setSmallIcon(android.R.drawable.ic_lock_silent_mode)
            .setContentTitle("EDIFIER 耳机")
            .setContentText(line1)
            .setOngoing(true)
            .setContentIntent(
                PendingIntent.getActivity(
                    this,
                    0,
                    packageManager.getLaunchIntentForPackage(packageName),
                    PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
                ),
            )
            .setCustomContentView(view)
            .setCustomBigContentView(view)
        return builder.build()
    }

    private fun action(action: String, level: Int, code: Int): PendingIntent {
        val intent = Intent(this, StatusNotificationService::class.java).setAction(action)
        if (level > 0) intent.putExtra(EXTRA_LEVEL, level)
        return PendingIntent.getService(
            this,
            code,
            intent,
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )
    }

    /** 把 ANC 切到指定档位（后台线程，写完再刷新通知）。 */
    private fun applyAnc(level: Int) {
        val bridge = BleBridge.live()
        if (bridge == null || !bridge.quickConnected()) return
        Thread {
            bridge.quickWrite(AncFrames.frame(AncFrames.OP_ANC_SET, byteArrayOf(level.toByte())))
            WidgetCache.remember(applicationContext, ancLevel = level)
        }.start()
    }

    companion object {
        const val CHANNEL_ID = "edifier_status"
        const val NOTIFICATION_ID = 4201
        const val ACTION_ANC = "com.edifier.ble.NOTIF_ANC"
        const val ACTION_REFRESH = "com.edifier.ble.NOTIF_REFRESH"
        const val ACTION_STOP = "com.edifier.ble.NOTIF_STOP"
        const val EXTRA_LEVEL = "level"

        /** 启动常驻通知。 */
        fun start(context: Context) {
            val intent = Intent(context, StatusNotificationService::class.java)
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
                context.startForegroundService(intent)
            } else {
                context.startService(intent)
            }
        }

        fun stop(context: Context) {
            context.startService(
                Intent(context, StatusNotificationService::class.java).setAction(ACTION_STOP),
            )
        }
    }
}

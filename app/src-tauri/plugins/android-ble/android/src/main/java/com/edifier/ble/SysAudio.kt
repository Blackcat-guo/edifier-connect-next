package com.edifier.ble

import android.annotation.SuppressLint
import android.content.Context
import android.media.AudioDeviceInfo
import android.media.AudioManager

/**
 * 系统侧 A2DP 端点的采样率（公开 API）。
 *
 * 为什么要它：需求 10 要求「安卓版通知栏显示耳机采样率」。协议侧的 `0x91`（HD 档）/
 * `0x48`（LDAC 档）在部分固件**不回包**（本机 Windows 真机实测如此），所以光靠设备回包
 * 拿不到采样率。Android 公开 API 能给的可靠事实是「A2DP 输出端点声明的采样率」，
 * 这也是系统当前实际能用的那一档。
 *
 * ⚠️ 事实边界：这里读到的是**端点支持的采样率**（取最大值作为上限），
 * 不是「此刻正在放的那一档」——那需要隐藏 API，系统不开放。所以展示时写「端点支持」，
 * 不写「正在播放」。
 */
internal object SysAudio {
    /** 端点支持的最大采样率（Hz）；读不到返回 null。 */
    @SuppressLint("MissingPermission")
    fun maxSampleRate(context: Context): Int? {
        val audio = context.applicationContext
            .getSystemService(Context.AUDIO_SERVICE) as? AudioManager ?: return null
        return try {
            val outs = audio.getDevices(AudioManager.GET_DEVICES_OUTPUTS) ?: return null
            val a2dp = outs.firstOrNull {
                it.type == AudioDeviceInfo.TYPE_BLUETOOTH_A2DP ||
                    it.type == AudioDeviceInfo.TYPE_BLE_HEADSET
            } ?: return null
            a2dp.sampleRates?.maxOrNull()
        } catch (e: Exception) {
            null
        }
    }

    /** 展示用文案，例如「48 kHz」；读不到返回 null（调用方显示「—」，不填 0）。 */
    fun sampleRateLabel(context: Context): String? {
        val hz = maxSampleRate(context) ?: return null
        return if (hz % 1000 == 0) "${hz / 1000} kHz" else "${hz / 1000.0} kHz"
    }
}

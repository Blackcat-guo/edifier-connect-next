package com.edifier.ble

import android.Manifest
import android.annotation.SuppressLint
import android.app.Activity
import android.bluetooth.BluetoothA2dp
import android.bluetooth.BluetoothAdapter
import android.bluetooth.BluetoothDevice
import android.bluetooth.BluetoothGatt
import android.bluetooth.BluetoothGattCallback
import android.bluetooth.BluetoothGattCharacteristic
import android.bluetooth.BluetoothGattDescriptor
import android.bluetooth.BluetoothManager
import android.bluetooth.BluetoothProfile
import android.bluetooth.le.ScanCallback
import android.bluetooth.le.ScanResult
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.content.pm.PackageManager
import android.media.AudioDeviceInfo
import android.media.AudioManager
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.util.Log
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSArray
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import java.util.UUID
import java.util.concurrent.ConcurrentLinkedQueue
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicBoolean

/**
 * 漫步者 GATT 桥（需求：Android 版要能像官方 App 那样控制耳机）。
 *
 * UUID 规律来自 APK 产品库与本机 Windows 真机实测：
 * 服务 `48097901-…`、通知 `48090001-…`、写入 `48090002-…`，公共后缀
 * `-1a48-11e9-ab14-d663bd873d93`。
 *
 * 线程模型：GATT 回调跑在 binder 线程，插件命令跑在 Tauri 线程，因此
 *  - 收包进 `ConcurrentLinkedQueue`，由 Rust 侧轮询 `drain` 取走；
 *  - 写入用 `writeLock` 串行化（GATT 同时只允许一个未完成的操作）。
 */
@TauriPlugin
class BleBridge(private val activity: Activity) : Plugin(activity) {
    private val serviceUuid: UUID = UUID.fromString("48097901-1a48-11e9-ab14-d663bd873d93")
    private val notifyUuid: UUID = UUID.fromString("48090001-1a48-11e9-ab14-d663bd873d93")
    private val writeUuid: UUID = UUID.fromString("48090002-1a48-11e9-ab14-d663bd873d93")
    private val cccdUuid: UUID = UUID.fromString("00002902-0000-1000-8000-00805f9b34fb")

    private var gatt: BluetoothGatt? = null
    private var writeChar: BluetoothGattCharacteristic? = null
    private val inbox = ConcurrentLinkedQueue<ByteArray>()
    private val writeLock = Object()
    private val connected = AtomicBoolean(false)
    private var lastError: String? = null
    private var deviceName: String = ""

    init {
        // 让通知栏快捷开关能复用这条 GATT（它拿不到 Invoke 通道）。
        attach(this)
    }

    private val adapter: BluetoothAdapter?
        get() {
            val mgr = activity.getSystemService(Context.BLUETOOTH_SERVICE) as? BluetoothManager
            return mgr?.adapter
        }

    // ---------------------------------------------------------------- 权限

    private val neededPermissions: Array<String>
        get() = when {
            Build.VERSION.SDK_INT >= Build.VERSION_CODES.S -> arrayOf(
                Manifest.permission.BLUETOOTH_SCAN,
                Manifest.permission.BLUETOOTH_CONNECT,
            )
            else -> arrayOf(Manifest.permission.ACCESS_FINE_LOCATION)
        }

    /**
     * 缺权限时**弹出系统授权框并如实报错**，不静默返回空列表。
     * 用户允许后再点一次即可（Tauri 插件命令无内建「等待授权」语义）。
     */
    private fun ensurePermissions(invoke: Invoke): Boolean {
        val missing = neededPermissions.filter {
            activity.checkSelfPermission(it) != PackageManager.PERMISSION_GRANTED
        }
        if (missing.isEmpty()) return true
        activity.runOnUiThread {
            activity.requestPermissions(missing.toTypedArray(), PERMISSION_REQUEST)
        }
        invoke.reject("需要蓝牙权限：${missing.joinToString(", ")}。已弹出系统授权框，允许后再点一次。")
        return false
    }

    // ---------------------------------------------------------------- 扫描

    @InvokeArg
    class ScanArgs {
        var durationMs: Long = 6000
    }

    @SuppressLint("MissingPermission")
    @Command
    fun scan(invoke: Invoke) {
        if (!ensurePermissions(invoke)) return
        val args = invoke.parseArgs(ScanArgs::class.java)
        val scanner = adapter?.bluetoothLeScanner
        if (scanner == null) {
            invoke.reject("没有可用的蓝牙适配器（请确认蓝牙已打开）")
            return
        }
        val devices = JSArray()
        val seen = HashSet<String>()
        val callback = object : ScanCallback() {
            override fun onScanResult(callbackType: Int, result: ScanResult) {
                val address = result.device.address ?: return
                if (!seen.add(address)) return
                val rec = result.scanRecord
                val obj = JSObject()
                obj.put("address", address)
                obj.put("name", rec?.deviceName ?: run {
                    @Suppress("DEPRECATION")
                    result.device.name ?: ""
                })
                if (result.rssi != 0) obj.put("rssi", result.rssi)
                // 厂商数据原样交给 Rust 判方言（厂商 id 2016 = 漫步者）
                val mfr = rec?.manufacturerSpecificData
                if (mfr != null) {
                    val arr = JSArray()
                    for (i in 0 until mfr.size()) {
                        val entry = JSObject()
                        entry.put("id", mfr.keyAt(i))
                        entry.put("hex", hex(mfr.valueAt(i)))
                        arr.put(entry)
                    }
                    obj.put("manufacturerData", arr)
                }
                devices.put(obj)
            }

            override fun onScanFailed(errorCode: Int) {
                lastError = "扫描失败（错误码 $errorCode）"
            }
        }
        scanner.startScan(callback)
        Handler(Looper.getMainLooper()).postDelayed({
            try {
                scanner.stopScan(callback)
            } catch (e: Exception) {
                Log.w(TAG, "stopScan: ${e.message}")
            }
            val out = JSObject()
            out.put("devices", devices)
            invoke.resolve(out)
        }, args.durationMs.coerceIn(1000, 30_000))
    }

    // ---------------------------------------------------------------- 连接

    @InvokeArg
    class ConnectArgs {
        var address: String = ""
    }

    @SuppressLint("MissingPermission")
    @Command
    fun connect(invoke: Invoke) {
        if (!ensurePermissions(invoke)) return
        val args = invoke.parseArgs(ConnectArgs::class.java)
        val btAdapter = adapter
        if (btAdapter == null || !btAdapter.isEnabled) {
            invoke.reject("蓝牙未开启")
            return
        }
        val device = try {
            btAdapter.getRemoteDevice(args.address)
        } catch (e: IllegalArgumentException) {
            invoke.reject("地址无效：${args.address}")
            return
        }

        closeGatt()
        inbox.clear()
        connected.set(false)
        lastError = null
        val ready = CountDownLatch(1)

        val callback = object : BluetoothGattCallback() {
            @SuppressLint("MissingPermission")
            override fun onConnectionStateChange(g: BluetoothGatt, status: Int, newState: Int) {
                if (newState == BluetoothProfile.STATE_CONNECTED) {
                    deviceName = try { g.device.name ?: "" } catch (e: Exception) { "" }
                    if (!g.discoverServices()) {
                        lastError = "连接成功但发现服务失败"
                        ready.countDown()
                    }
                } else {
                    connected.set(false)
                    if (status != BluetoothGatt.GATT_SUCCESS) {
                        lastError = "GATT 断开（status=$status）"
                    }
                    ready.countDown()
                }
            }

            override fun onServicesDiscovered(g: BluetoothGatt, status: Int) {
                if (status != BluetoothGatt.GATT_SUCCESS) {
                    lastError = "发现服务失败（status=$status）"
                    ready.countDown()
                    return
                }
                val service = g.getService(serviceUuid)
                if (service == null) {
                    lastError = "耳机上没有漫步者服务 $serviceUuid（型号可能不支持）"
                    ready.countDown()
                    return
                }
                val write = service.getCharacteristic(writeUuid)
                val notify = service.getCharacteristic(notifyUuid)
                if (write == null || notify == null) {
                    lastError = "缺少写入/通知特征（write=$writeUuid notify=$notifyUuid）"
                    ready.countDown()
                    return
                }
                writeChar = write
                @Suppress("DEPRECATION")
                g.setCharacteristicNotification(notify, true)
                val cccd = notify.getDescriptor(cccdUuid)
                if (cccd != null) {
                    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
                        g.writeDescriptor(cccd, BluetoothGattDescriptor.ENABLE_NOTIFICATION_VALUE)
                    } else {
                        @Suppress("DEPRECATION")
                        cccd.value = BluetoothGattDescriptor.ENABLE_NOTIFICATION_VALUE
                        @Suppress("DEPRECATION")
                        g.writeDescriptor(cccd)
                    }
                }
                gatt = g
                connected.set(true)
                ready.countDown()
            }

            override fun onCharacteristicChanged(
                g: BluetoothGatt,
                characteristic: BluetoothGattCharacteristic,
                value: ByteArray,
            ) {
                inbox.add(value)
            }

            @Deprecated("Android 13 起走上面的新签名")
            override fun onCharacteristicChanged(
                g: BluetoothGatt,
                characteristic: BluetoothGattCharacteristic,
            ) {
                @Suppress("DEPRECATION")
                val v = characteristic.value
                if (v != null) inbox.add(v)
            }

            override fun onCharacteristicWrite(
                g: BluetoothGatt,
                characteristic: BluetoothGattCharacteristic,
                status: Int,
            ) {
                synchronized(writeLock) { writeLock.notifyAll() }
            }
        }

        val g = device.connectGatt(activity, false, callback, BluetoothDevice.TRANSPORT_LE)
        if (g == null) {
            invoke.reject("发起 GATT 连接失败（系统拒绝）")
            return
        }
        gatt = g

        // 建链 + 发现服务 + 打开通知通常 1–3 s；给 15 s 上限，超时如实报错。
        val ok = ready.await(15, TimeUnit.SECONDS)
        if (!ok) {
            closeGatt()
            invoke.reject("连接超时：15 s 内没有完成服务发现（耳机可能被其它主机占用）")
            return
        }
        val err = lastError
        if (err != null || !connected.get()) {
            closeGatt()
            invoke.reject(err ?: "连接未建立")
            return
        }
        val out = JSObject()
        out.put("name", deviceName)
        out.put("address", args.address)
        invoke.resolve(out)
    }

    // ---------------------------------------------------------------- 读写

    @InvokeArg
    class WriteArgs {
        var data: String = ""
    }

    @SuppressLint("MissingPermission")
    @Command
    fun write(invoke: Invoke) {
        val args = invoke.parseArgs(WriteArgs::class.java)
        val bytes = unhex(args.data)
        if (bytes == null) {
            invoke.reject("数据不是合法的十六进制串")
            return
        }
        val err = quickWrite(bytes)
        if (err == null) invoke.resolve() else invoke.reject(err)
    }

    /**
     * 写一帧（供 [AncTileService] 与上面的 `write` 命令共用）。
     *
     * `WRITE_TYPE_NO_RESPONSE` 不会触发 `onCharacteristicWrite`，所以这里**不等回调**——
     * 之前等 2 s 只是白等（旧实现每条写入都白等 2 秒）。返回值 null 表示成功。
     */
    @SuppressLint("MissingPermission")
    internal fun quickWrite(bytes: ByteArray): String? {
        val g = gatt ?: return "链路未连接"
        val ch = writeChar ?: return "链路未连接"
        if (!connected.get()) return "链路未连接"
        val ok = synchronized(writeLock) {
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
                g.writeCharacteristic(
                    ch,
                    bytes,
                    BluetoothGattCharacteristic.WRITE_TYPE_NO_RESPONSE,
                ) == BluetoothGatt.GATT_SUCCESS
            } else {
                @Suppress("DEPRECATION")
                run {
                    ch.writeType = BluetoothGattCharacteristic.WRITE_TYPE_NO_RESPONSE
                    @Suppress("DEPRECATION")
                    ch.value = bytes
                    @Suppress("DEPRECATION")
                    g.writeCharacteristic(ch)
                }
            }
        }
        return if (ok) null else "GATT 写入未被系统接受（链路可能已断）"
    }

    /** 取走全部已收分片（供快捷开关使用）。 */
    internal fun takeInbox(): List<ByteArray> {
        val out = ArrayList<ByteArray>()
        while (true) {
            val chunk = inbox.poll() ?: break
            out.add(chunk)
        }
        return out
    }

    /** 链路是否可用（供快捷开关判状态，不谎报）。 */
    internal fun quickConnected(): Boolean = connected.get() && gatt != null

    @Command
    fun drain(invoke: Invoke) {
        val out = JSArray()
        while (true) {
            val chunk = inbox.poll() ?: break
            out.put(hex(chunk))
        }
        val obj = JSObject()
        obj.put("chunks", out)
        invoke.resolve(obj)
    }

    @Command
    fun status(invoke: Invoke) {
        val obj = JSObject()
        obj.put("connected", connected.get())
        obj.put("name", deviceName)
        obj.put("error", lastError ?: "")
        invoke.resolve(obj)
    }

    /**
     * 系统侧 A2DP 能力与采样率（公开 API）。
     *
     * 为什么需要它：协议侧的 `0x91`（HD 编码档）与 `0x48`（LDAC 档）在部分固件上**不回包**
     * （本机 Windows 实测就是这样）。官方 App 的「采样率」显示因此不能只依赖设备回包。
     *
     * ⚠️ 事实核查（对着 `android-36/android.jar` 的 `javap` 输出逐条确认）：
     * `BluetoothA2dp` **没有公开的 `getCodecStatus()`**（那是隐藏 API，编译不过；
     * `android.jar` 里只有 `getSupportedCodecTypes()`、`getConnectedDevices()` 等公开方法）。
     * 因此这里如实报告**公开 API 能证明的两件事**，不谎报「当前正在用哪个编码」：
     * 1. `supportedCodecs`：手机与这副耳机协商出来的**可用编码集合**（`getSupportedCodecTypes`）；
     * 2. `sampleRates` / `bitsPerSample`：A2DP 输出端点**支持的**采样率与位深
     *    （`AudioManager.getDevices(GET_DEVICES_OUTPUTS)` → `AudioDeviceInfo`）。
     * 想要「此刻实际在放什么编码」需要隐藏 API 或厂商接口，Android 上拿不到 ⇒ 如实标注。
     */
    @SuppressLint("MissingPermission")
    @Command
    fun codecStatus(invoke: Invoke) {
        if (!ensurePermissions(invoke)) return
        val bt = adapter
        if (bt == null) {
            invoke.reject("没有可用的蓝牙适配器（请确认蓝牙已打开）")
            return
        }
        // A2DP 代理是异步给的：用 latch 等 5 秒，拿不到就说清楚。
        val latch = CountDownLatch(1)
        var a2dp: BluetoothA2dp? = null
        val listener = object : BluetoothProfile.ServiceListener {
            override fun onServiceConnected(profile: Int, proxy: BluetoothProfile) {
                if (profile == BluetoothProfile.A2DP) a2dp = proxy as? BluetoothA2dp
                latch.countDown()
            }

            override fun onServiceDisconnected(profile: Int) {
                if (profile == BluetoothProfile.A2DP) a2dp = null
            }
        }
        if (!bt.getProfileProxy(activity, listener, BluetoothProfile.A2DP)) {
            invoke.reject("拿不到 A2DP 代理（系统蓝牙可能未开启）")
            return
        }
        try {
            if (!latch.await(5, TimeUnit.SECONDS) || a2dp == null) {
                invoke.reject("等待系统 A2DP 服务超时（5 秒）")
                return
            }
            val proxy = a2dp!!
            val obj = JSObject()

            // 1) 可用编码集合（公开 API）。
            val codecs = try {
                proxy.supportedCodecTypes
                    ?.map { it.codecName }
                    ?.filter { it.isNotBlank() }
                    ?: emptyList()
            } catch (e: SecurityException) {
                emptyList()
            }
            obj.put("supportedCodecs", JSArray(codecs.toTypedArray()))

            // 2) 已连接的 A2DP 设备（公开 API）。
            val connectedNames = try {
                proxy.connectedDevices
                    ?.map { it.name ?: it.address }
                    ?: emptyList()
            } catch (e: SecurityException) {
                emptyList()
            }
            obj.put("connectedDevices", JSArray(connectedNames.toTypedArray()))

            // 3) A2DP 输出端点支持的采样率/位深（公开 API）。
            val audio = activity.getSystemService(Context.AUDIO_SERVICE) as? AudioManager
            var rates = emptyList<Int>()
            var bits = 0
            var endpoint = ""
            if (audio != null) {
                try {
                    val outs = audio.getDevices(AudioManager.GET_DEVICES_OUTPUTS)
                    val a2dpOut = outs?.firstOrNull {
                        it.type == AudioDeviceInfo.TYPE_BLUETOOTH_A2DP ||
                            it.type == AudioDeviceInfo.TYPE_BLE_HEADSET
                    }
                    if (a2dpOut != null) {
                        rates = a2dpOut.sampleRates?.sorted() ?: emptyList()
                        endpoint = a2dpOut.productName?.toString() ?: ""
                        // 位深在公开 API 里没有直接字段；用 16bit 作为蓝牙 A2DP 的通行值并标注。
                        bits = 16
                    }
                } catch (e: Exception) {
                    Log.w(TAG, "getDevices: ${e.message}")
                }
            }
            obj.put("sampleRates", JSArray(rates.toTypedArray()))
            obj.put("bitsPerSample", bits)
            obj.put("endpoint", endpoint)

            val highest = rates.maxOrNull() ?: 0
            val available = rates.isNotEmpty()
            obj.put("available", available)
            obj.put("sampleRateHz", highest)
            obj.put(
                "note",
                when {
                    !available -> "系统还没报告 A2DP 输出端点（可能未连接或未在放音频）"
                    else -> "公开 API 只能给出端点支持的采样率上限；" +
                        "此刻实际在用的编码需要隐藏 API，系统未开放"
                }
            )
            invoke.resolve(obj)
        } finally {
            try {
                // 注意：这里用捕获的 `a2dp`（不是 try 块里的局部 `proxy`，那个在块外不可见）。
                a2dp?.let { bt.closeProfileProxy(BluetoothProfile.A2DP, it) }
            } catch (e: Exception) {
                Log.w(TAG, "closeProfileProxy: ${e.message}")
            }
        }
    }

    @InvokeArg
    class BondArgs {
        var address: String = ""
    }

    /**
     * 发起系统配对（`createBond`），等配对结果再返回。
     *
     * 官方 App 的「配对弹窗」本质就是这一步：BLE 能扫到但要读写加密特征前必须先配对。
     * 这里用 `ACTION_BOND_STATE_CHANGED` 广播等结果，超时如实报错，不假装成功。
     */
    @SuppressLint("MissingPermission")
    @Command
    fun bond(invoke: Invoke) {
        if (!ensurePermissions(invoke)) return
        val bt = adapter
        if (bt == null) {
            invoke.reject("没有可用的蓝牙适配器（请确认蓝牙已打开）")
            return
        }
        val args = invoke.parseArgs(BondArgs::class.java)
        val remote = try {
            bt.getRemoteDevice(args.address)
        } catch (e: IllegalArgumentException) {
            invoke.reject("设备地址不合法：${args.address}")
            return
        }
        if (remote.bondState == BluetoothDevice.BOND_BONDED) {
            val obj = JSObject()
            obj.put("bonded", true)
            obj.put("note", "已经配对过了")
            invoke.resolve(obj)
            return
        }
        val latch = CountDownLatch(1)
        var state = remote.bondState
        val receiver = object : BroadcastReceiver() {
            override fun onReceive(ctx: Context, intent: Intent) {
                if (intent.action != BluetoothDevice.ACTION_BOND_STATE_CHANGED) return
                @Suppress("DEPRECATION")
                val dev = intent.getParcelableExtra<BluetoothDevice>(BluetoothDevice.EXTRA_DEVICE)
                if (dev?.address != remote.address) return
                state = intent.getIntExtra(
                    BluetoothDevice.EXTRA_BOND_STATE,
                    remote.bondState,
                )
                if (state != BluetoothDevice.BOND_BONDING) latch.countDown()
            }
        }
        activity.registerReceiver(receiver, IntentFilter(BluetoothDevice.ACTION_BOND_STATE_CHANGED))
        try {
            if (!remote.createBond()) {
                invoke.reject("系统拒绝发起配对（请到系统蓝牙设置里手动配对）")
                return
            }
            if (!latch.await(30, TimeUnit.SECONDS)) {
                invoke.reject("配对超时（30 秒）：请确认耳机处于可配对状态，或到系统蓝牙设置里手动配对")
                return
            }
            val obj = JSObject()
            obj.put("bonded", state == BluetoothDevice.BOND_BONDED)
            obj.put("note", if (state == BluetoothDevice.BOND_BONDED) "" else "配对未完成（状态码 $state）")
            invoke.resolve(obj)
        } catch (e: Exception) {
            invoke.reject("配对过程出错：${e.message}")
        } finally {
            try {
                activity.unregisterReceiver(receiver)
            } catch (e: Exception) {
                Log.w(TAG, "unregisterReceiver: ${e.message}")
            }
        }
    }

    @SuppressLint("MissingPermission")
    @Command
    fun disconnect(invoke: Invoke) {
        closeGatt()
        invoke.resolve()
    }

    @InvokeArg
    class NotificationArgs {
        /** "start" 或 "stop"。 */
        var action: String = "start"
    }

    /**
     * 开/关常驻通知（需求 10）。
     *
     * 放在 Kotlin 侧是因为通知服务必须由系统按前台服务规则启动；
     * Rust 侧只负责转发意图，不自己 new Service。
     */
    @Command
    fun notification(invoke: Invoke) {
        val args = invoke.parseArgs(NotificationArgs::class.java)
        when (args.action) {
            "start" -> {
                // Android 13 (API 33) 起 POST_NOTIFICATIONS 是运行时权限：没授权的话
                // startForegroundService 仍能跑，但通知不会显示——用户会以为「没生效」。
                // 所以先申请，如实回报。
                if (!ensureNotificationPermission(invoke)) return
                StatusNotificationService.start(activity)
            }
            "stop" -> StatusNotificationService.stop(activity)
            else -> {
                invoke.reject("未知操作：${args.action}（只支持 start / stop）")
                return
            }
        }
        val obj = JSObject()
        obj.put("action", args.action)
        invoke.resolve(obj)
    }

    /**
     * Android 13+ 需要 POST_NOTIFICATIONS 运行时权限。
     *
     * 返回 false 表示已弹系统授权框并 reject 了调用方，用户允许后再点一次即可。
     * Android 12 及以下没有这个权限，直接放行。
     */
    private fun ensureNotificationPermission(invoke: Invoke): Boolean {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.TIRAMISU) return true
        val perm = Manifest.permission.POST_NOTIFICATIONS
        if (activity.checkSelfPermission(perm) == PackageManager.PERMISSION_GRANTED) return true
        activity.runOnUiThread {
            activity.requestPermissions(arrayOf(perm), PERMISSION_REQUEST)
        }
        invoke.reject("需要通知权限（POST_NOTIFICATIONS）。已弹出系统授权框，允许后再点一次。")
        return false
    }

    @SuppressLint("MissingPermission")
    private fun closeGatt() {
        try {
            gatt?.disconnect()
            gatt?.close()
        } catch (e: Exception) {
            Log.w(TAG, "closeGatt: ${e.message}")
        }
        gatt = null
        writeChar = null
        connected.set(false)
    }

    private fun hex(bytes: ByteArray): String =
        bytes.joinToString("") { "%02X".format(it) }

    /** 十六进制串 → 字节；长度奇数或含非十六进制字符返回 null（调用方如实报错）。 */
    private fun unhex(text: String): ByteArray? {
        val s = text.trim()
        if (s.length % 2 != 0) return null
        val out = ByteArray(s.length / 2)
        for (i in out.indices) {
            val hi = Character.digit(s[i * 2], 16)
            val lo = Character.digit(s[i * 2 + 1], 16)
            if (hi < 0 || lo < 0) return null
            out[i] = ((hi shl 4) or lo).toByte()
        }
        return out
    }

    companion object {
        private const val TAG = "EdifierBle"
        private const val PERMISSION_REQUEST = 0x8101

        /**
         * 当前活着的桥实例。
         *
         * 供通知栏快捷开关（[AncTileService]）复用同一条 GATT——它在没有 Activity 的
         * 上下文里运行，拿不到 Tauri 的 Invoke 通道，只能走这个引用。
         * 为 null 表示应用还没启动过或已销毁，此时快捷开关如实显示「未连接」。
         */
        @Volatile
        private var live: BleBridge? = null

        internal fun live(): BleBridge? = live

        private fun attach(bridge: BleBridge) {
            live = bridge
        }
    }
}

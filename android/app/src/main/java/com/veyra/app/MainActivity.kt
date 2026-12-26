package com.veyra.app

import android.Manifest
import android.annotation.SuppressLint
import android.bluetooth.BluetoothDevice
import android.os.Build
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.compose.setContent
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.gestures.waitForUpOrCancellation
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Slider
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.veyra.app.haptics.HapticEngine
import com.veyra.app.networking.BluetoothVeyraClient
import com.veyra.app.networking.ControllerTransport
import com.veyra.app.networking.CustomStudioControl
import com.veyra.app.networking.DiscoveredServer
import com.veyra.app.networking.VeyraClient
import com.veyra.app.protocol.InputPacket
import com.veyra.app.protocol.VeyraButtons
import com.veyra.app.protocol.VeyraModes
import com.veyra.app.sensors.ImuSnapshot
import com.veyra.app.sensors.SensorEngine
import com.veyra.app.ui.controller.AnalogStickCanvas
import com.veyra.app.ui.controller.SteeringWheelCanvas
import com.veyra.app.ui.theme.VeyraPalette
import com.veyra.app.ui.theme.VeyraTheme
import com.veyra.app.ui.theme.VeyraThemes
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch
import kotlin.math.roundToInt

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContent {
            var themeIndex by remember { mutableIntStateOf(0) }
            VeyraTheme(themeIndex = themeIndex) {
                val palette = VeyraThemes.getOrElse(themeIndex) { VeyraThemes.first() }
                Surface(modifier = Modifier.fillMaxSize(), color = palette.bg) {
                    VeyraAppRoot(
                        palette = palette,
                        onThemeChange = { themeIndex = it.coerceIn(0, VeyraThemes.lastIndex) },
                    )
                }
            }
        }
    }
}

@Composable
private fun VeyraAppRoot(
    palette: VeyraPalette,
    onThemeChange: (Int) -> Unit,
) {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    val haptics = remember { HapticEngine(context) }

    var activeTransport by remember { mutableStateOf<ControllerTransport?>(null) }

    if (activeTransport == null) {
        PairingScreen(
            palette = palette,
            onConnected = { t ->
                activeTransport = t
                haptics.tapFeedback(140)
            },
        )
    } else {
        LiveControllerScreen(
            transport = activeTransport!!,
            palette = palette,
            haptics = haptics,
            onThemeChange = onThemeChange,
            onDisconnect = {
                val closing = activeTransport
                activeTransport = null
                scope.launch { closing?.disconnect() }
            },
        )
    }
}

@SuppressLint("MissingPermission")
@Composable
private fun PairingScreen(
    palette: VeyraPalette,
    onConnected: (ControllerTransport) -> Unit,
) {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    var useBluetooth by remember { mutableStateOf(false) }
    var hostInput by remember { mutableStateOf("") }
    var pinInput by remember { mutableStateOf("") }
    var deviceName by remember { mutableStateOf(Build.MODEL ?: "Android Controller") }
    var statusMsg by remember { mutableStateOf("Choose Wi-Fi/Hotspot or Bluetooth, enter PIN from Veyra Desktop, and Connect.") }
    var isError by remember { mutableStateOf(false) }
    var busy by remember { mutableStateOf(false) }
    var discovered by remember { mutableStateOf<List<DiscoveredServer>>(emptyList()) }
    var btDevices by remember { mutableStateOf<List<BluetoothDevice>>(emptyList()) }
    var selectedBt by remember { mutableStateOf<BluetoothDevice?>(null) }

    val btPermLauncher = rememberLauncherForActivityResult(
        contract = ActivityResultContracts.RequestPermission(),
    ) { granted ->
        if (granted) {
            btDevices = BluetoothVeyraClient.bondedDevices(context)
            selectedBt = btDevices.firstOrNull()
        } else {
            isError = true
            statusMsg = "Bluetooth Connect permission is required for Bluetooth SPP."
        }
    }

    Row(
        modifier = Modifier
            .fillMaxSize()
            .background(palette.bg)
            .padding(18.dp),
        horizontalArrangement = Arrangement.spacedBy(16.dp),
    ) {
        Column(
            modifier = Modifier.weight(1.1f).verticalScroll(rememberScrollState()),
            verticalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                Text("Veyra", style = MaterialTheme.typography.headlineMedium, color = palette.text, fontWeight = FontWeight.Bold)
                SmallPill("Wi-Fi / Hotspot", selected = !useBluetooth, accent = palette.accent) { useBluetooth = false }
                SmallPill("Bluetooth", selected = useBluetooth, accent = palette.accent) {
                    useBluetooth = true
                    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
                        btPermLauncher.launch(Manifest.permission.BLUETOOTH_CONNECT)
                    } else {
                        btDevices = BluetoothVeyraClient.bondedDevices(context)
                        selectedBt = btDevices.firstOrNull()
                    }
                }
            }
            Text(statusMsg, color = if (isError) Color(0xFFFCA5A5) else Color(0xFF94A3B8), fontSize = 12.sp)

            if (!useBluetooth) {
                OutlinedTextField(
                    value = hostInput,
                    onValueChange = { hostInput = it },
                    label = { Text("Windows PC LAN IP") },
                    singleLine = true,
                    modifier = Modifier.fillMaxWidth(),
                )
            }
            Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                OutlinedTextField(
                    value = pinInput,
                    onValueChange = { pinInput = it.filter { ch -> ch.isDigit() }.take(6) },
                    label = { Text("6-Digit PIN") },
                    singleLine = true,
                    modifier = Modifier.weight(1f),
                )
                OutlinedTextField(
                    value = deviceName,
                    onValueChange = { deviceName = it.take(32) },
                    label = { Text("Device Name") },
                    singleLine = true,
                    modifier = Modifier.weight(1.2f),
                )
            }
            Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                Button(
                    enabled = !busy && pinInput.length == 6 && (if (useBluetooth) selectedBt != null else hostInput.isNotBlank()),
                    colors = ButtonDefaults.buttonColors(containerColor = palette.accent),
                    onClick = {
                        busy = true
                        isError = false
                        scope.launch {
                            if (useBluetooth && selectedBt != null) {
                                val bt = BluetoothVeyraClient(selectedBt!!)
                                val res = bt.pair(deviceName, pinInput)
                                busy = false
                                if (res.ok) onConnected(bt) else { isError = true; statusMsg = res.error ?: "BT pair failed" }
                            } else {
                                val wifi = VeyraClient(hostInput.trim())
                                val res = wifi.pair(deviceName, pinInput, "wifi")
                                busy = false
                                if (res.ok) onConnected(wifi) else { wifi.disconnect(); isError = true; statusMsg = res.error ?: "Pair failed" }
                            }
                        }
                    },
                ) { Text(if (busy) "Connecting..." else "Connect") }

                if (!useBluetooth) {
                    OutlinedButton(
                        enabled = !busy,
                        onClick = {
                            busy = true
                            statusMsg = "Scanning LAN (UDP 48150)..."
                            scope.launch {
                                val list = VeyraClient.discoverServers()
                                discovered = list
                                busy = false
                                if (list.isEmpty()) {
                                    isError = true
                                    statusMsg = "No PC found. Enter IP manually or allow UDP 48150 in Windows Firewall."
                                } else {
                                    hostInput = list.first().host
                                    isError = false
                                    statusMsg = "Found ${list.size} PC(s). Enter the 6-digit PIN and press Connect."
                                }
                            }
                        },
                    ) { Text("Scan LAN") }
                }
            }
        }

        Column(
            modifier = Modifier
                .weight(0.9f)
                .clip(RoundedCornerShape(14.dp))
                .background(palette.panel)
                .border(1.dp, Color(0xFF26334D), RoundedCornerShape(14.dp))
                .padding(14.dp),
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            Text(if (useBluetooth) "Paired Bluetooth PCs" else "Discovered PCs", color = palette.text, fontWeight = FontWeight.SemiBold)
            if (useBluetooth) {
                if (btDevices.isEmpty()) {
                    Text("Pair your Windows PC in Android Bluetooth Settings first, then tap Bluetooth above.", color = Color(0xFF94A3B8), fontSize = 12.sp)
                } else btDevices.forEach { d ->
                    Box(
                        modifier = Modifier.fillMaxWidth().clip(RoundedCornerShape(8.dp)).background(palette.bg)
                            .border(1.dp, if (selectedBt?.address == d.address) palette.secondary else Color(0xFF26334D), RoundedCornerShape(8.dp))
                            .clickable { selectedBt = d }.padding(10.dp),
                    ) { Text(d.name ?: d.address, color = palette.text, fontSize = 13.sp) }
                }
            } else {
                if (discovered.isEmpty()) {
                    Text("Tap Scan LAN to find Veyra Desktop on your Wi-Fi or hotspot.", color = Color(0xFF94A3B8), fontSize = 12.sp)
                } else discovered.forEach { pc ->
                    Column(
                        modifier = Modifier.fillMaxWidth().clip(RoundedCornerShape(8.dp)).background(palette.bg)
                            .border(1.dp, if (hostInput == pc.host) palette.secondary else Color(0xFF26334D), RoundedCornerShape(8.dp))
                            .clickable { hostInput = pc.host }.padding(10.dp),
                    ) {
                        Text(pc.name, color = palette.text, fontWeight = FontWeight.Medium)
                        Text("${pc.host} · ${pc.activeClients}/8", color = palette.secondary, fontSize = 12.sp)
                    }
                }
            }
        }
    }
}

@Composable
private fun LiveControllerScreen(
    transport: ControllerTransport,
    palette: VeyraPalette,
    haptics: HapticEngine,
    onThemeChange: (Int) -> Unit,
    onDisconnect: () -> Unit,
) {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    var modeId by remember { mutableIntStateOf(VeyraModes.GAMEPAD) }
    var gyroEnabled by remember { mutableStateOf(false) }
    var showSettings by remember { mutableStateOf(false) }
    var hapticGain by remember { mutableFloatStateOf(1f) }
    var customControls by remember { mutableStateOf<List<CustomStudioControl>>(emptyList()) }

    var buttonsMask by remember { mutableIntStateOf(0) }
    var leftX by remember { mutableIntStateOf(0) }
    var leftY by remember { mutableIntStateOf(0) }
    var rightX by remember { mutableIntStateOf(0) }
    var rightY by remember { mutableIntStateOf(0) }
    var leftTrigger by remember { mutableIntStateOf(0) }
    var rightTrigger by remember { mutableIntStateOf(0) }
    var imu by remember { mutableStateOf(ImuSnapshot()) }
    var rttMs by remember { mutableLongStateOf(-1L) }

    val stateRef = remember {
        object {
            var buttons = 0; var lx: Short = 0; var ly: Short = 0; var rx: Short = 0; var ry: Short = 0
            var lt = 0; var rt = 0; var mode = 0; var hasImu = false; var snap = ImuSnapshot()
        }
    }
    stateRef.buttons = buttonsMask
    stateRef.lx = leftX.toShort()
    stateRef.ly = leftY.toShort()
    stateRef.rx = rightX.toShort()
    stateRef.ry = rightY.toShort()
    stateRef.lt = leftTrigger
    stateRef.rt = rightTrigger
    stateRef.mode = modeId
    stateRef.hasImu = gyroEnabled
    stateRef.snap = imu

    LaunchedEffect(transport) {
        customControls = transport.fetchCustomControls()
    }

    DisposableEffect(gyroEnabled) {
        val sensor = if (gyroEnabled) SensorEngine(context) { imu = it }.also { it.start() } else null
        onDispose { sensor?.stop() }
    }

    // 125 Hz UDP/Bluetooth input streaming loop
    LaunchedEffect(transport) {
        while (isActive) {
            val s = stateRef
            try {
                transport.sendInput(
                    InputPacket(
                        hasImu = s.hasImu,
                        modeId = s.mode,
                        buttons = s.buttons,
                        leftStickX = s.lx,
                        leftStickY = s.ly,
                        rightStickX = s.rx,
                        rightStickY = s.ry,
                        leftTrigger = s.lt,
                        rightTrigger = s.rt,
                        gyroX = if (s.hasImu) s.snap.gyroX else 0,
                        gyroY = if (s.hasImu) s.snap.gyroY else 0,
                        gyroZ = if (s.hasImu) s.snap.gyroZ else 0,
                        accelX = if (s.hasImu) s.snap.accelX else 0,
                        accelY = if (s.hasImu) s.snap.accelY else 0,
                    ),
                )
            } catch (_: Exception) {}
            delay(8L)
        }
    }

    // 500ms Heartbeat RTT + PC mode/theme sync loop
    LaunchedEffect(transport) {
        while (isActive) {
            try { transport.sendHeartbeat() } catch (_: Exception) {}
            delay(500L)
        }
    }

    LaunchedEffect(transport) {
        launch(Dispatchers.IO) {
            while (isActive) {
                transport.receiveFeedback(
                    onRumble = { r -> haptics.rumble(r.strongMotor, r.weakMotor, r.durationMs.toLong()) },
                    onHeartbeat = { ms, pushedMode, pushedTheme, modePushed ->
                        rttMs = ms
                        onThemeChange(pushedTheme)
                        if (modePushed) modeId = pushedMode
                    },
                )
            }
        }
    }

    fun setBit(bit: Int, pressed: Boolean) {
        if (pressed) {
            if ((buttonsMask and bit) == 0) haptics.tapFeedback(55)
            buttonsMask = buttonsMask or bit
        } else {
            buttonsMask = buttonsMask and bit.inv()
        }
    }

    Column(modifier = Modifier.fillMaxSize().background(palette.bg).padding(10.dp), verticalArrangement = Arrangement.SpaceBetween) {
        // Header bar
        Row(
            modifier = Modifier.fillMaxWidth().clip(RoundedCornerShape(10.dp)).background(palette.panel).padding(horizontal = 10.dp, vertical = 5.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.SpaceBetween,
        ) {
            Text(
                text = "P${transport.playerSlot} · " + (if (rttMs >= 0) "${rttMs}ms" else "--ms"),
                color = palette.secondary, fontSize = 11.sp, fontWeight = FontWeight.SemiBold,
            )
            Row(horizontalArrangement = Arrangement.spacedBy(4.dp)) {
                (0..6).forEach { id ->
                    SmallPill(VeyraModes.label(id), selected = modeId == id, accent = palette.accent) { modeId = id }
                }
                SmallPill(if (gyroEnabled) "Gyro" else "Gyro Off", selected = gyroEnabled, accent = palette.accent) { gyroEnabled = !gyroEnabled }
                SmallPill("Opts", selected = showSettings, accent = palette.accent) { showSettings = !showSettings }
                SmallPill("Exit", selected = false, accent = palette.accent, danger = true, onClick = onDisconnect)
            }
        }

        if (showSettings) {
            Row(
                modifier = Modifier.fillMaxWidth().clip(RoundedCornerShape(10.dp)).background(palette.panel).padding(10.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                Text("Haptics ${(hapticGain * 100).roundToInt()}%", color = palette.text, fontSize = 12.sp)
                Slider(value = hapticGain, onValueChange = { hapticGain = it; haptics.gain = it }, modifier = Modifier.weight(1f))
                SmallPill("Sync Layout", selected = false, accent = palette.accent) {
                    scope.launch { customControls = transport.fetchCustomControls() }
                }
                SmallPill("Test Tap", selected = false, accent = palette.accent) { haptics.tapFeedback(200) }
            }
        }

        // Dedicated real controller mode UI
        Box(modifier = Modifier.weight(1f).fillMaxWidth(), contentAlignment = Alignment.Center) {
            when (modeId) {
                VeyraModes.RACING_WHEEL, VeyraModes.TRUCK_SIM -> Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceEvenly,
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    HoldBtn("BRAKE", 88.dp, 130.dp, palette) { leftTrigger = if (it) 255 else 0 }
                    Column(horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(8.dp)) {
                        SteeringWheelCanvas(accent = palette.accent) { steer ->
                            leftX = (steer * 32767f).roundToInt().coerceIn(-32768, 32767)
                        }
                        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            HoldBtn(if (modeId == VeyraModes.TRUCK_SIM) "RNG" else "G-", 60.dp, 36.dp, palette) { setBit(VeyraButtons.LEFT_SHOULDER, it) }
                            HoldBtn(if (modeId == VeyraModes.TRUCK_SIM) "HORN" else "HB", 60.dp, 36.dp, palette) { setBit(VeyraButtons.SOUTH_A, it) }
                            HoldBtn(if (modeId == VeyraModes.TRUCK_SIM) "SPL" else "G+", 60.dp, 36.dp, palette) { setBit(VeyraButtons.RIGHT_SHOULDER, it) }
                            HoldBtn(if (modeId == VeyraModes.TRUCK_SIM) "HAZ" else "NOS", 60.dp, 36.dp, palette) { setBit(VeyraButtons.WEST_X, it) }
                        }
                    }
                    HoldBtn("GAS", 88.dp, 150.dp, palette) { rightTrigger = if (it) 255 else 0 }
                }

                VeyraModes.AIRCRAFT_COCKPIT -> Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceEvenly,
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Column(horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(6.dp)) {
                        Text("THROTTLE ${(rightTrigger / 255f * 100).roundToInt()}%", color = palette.secondary, fontSize = 11.sp)
                        Slider(
                            value = rightTrigger / 255f,
                            onValueChange = { rightTrigger = (it * 255f).roundToInt() },
                            modifier = Modifier.width(150.dp),
                        )
                        Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                            HoldBtn("FLAP-", 66.dp, 40.dp, palette) { setBit(VeyraButtons.LEFT_SHOULDER, it) }
                            HoldBtn("FLAP+", 66.dp, 40.dp, palette) { setBit(VeyraButtons.RIGHT_SHOULDER, it) }
                        }
                    }
                    AnalogStickCanvas(modifier = Modifier.size(165.dp), accent = palette.accent) { x, y ->
                        leftX = (x * 32767f).roundToInt()
                        leftY = (-y * 32767f).roundToInt()
                    }
                    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                        HoldBtn("FIRE", 96.dp, 54.dp, palette) { setBit(VeyraButtons.SOUTH_A, it) }
                        HoldBtn("GEAR", 96.dp, 44.dp, palette) { setBit(VeyraButtons.NORTH_Y, it) }
                        HoldBtn("BRAKE", 96.dp, 44.dp, palette) { leftTrigger = if (it) 255 else 0 }
                    }
                }

                VeyraModes.HORSE_RIDING -> Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceEvenly,
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    AnalogStickCanvas(modifier = Modifier.size(150.dp), accent = palette.accent) { x, y ->
                        leftX = (x * 32767f).roundToInt(); leftY = (-y * 32767f).roundToInt()
                    }
                    Column(verticalArrangement = Arrangement.spacedBy(8.dp), horizontalAlignment = Alignment.CenterHorizontally) {
                        HoldBtn("WHISTLE", 96.dp, 40.dp, palette) { setBit(VeyraButtons.DPAD_UP, it) }
                        HoldBtn("GALLOP", 110.dp, 56.dp, palette) { setBit(VeyraButtons.SOUTH_A, it) }
                        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            HoldBtn("SLOW", 68.dp, 42.dp, palette) { setBit(VeyraButtons.EAST_B, it) }
                            HoldBtn("JUMP", 68.dp, 42.dp, palette) { setBit(VeyraButtons.NORTH_Y, it) }
                        }
                    }
                    AnalogStickCanvas(modifier = Modifier.size(130.dp), accent = palette.secondary) { x, y ->
                        rightX = (x * 32767f).roundToInt(); rightY = (-y * 32767f).roundToInt()
                    }
                }

                VeyraModes.SPACE_PANEL -> Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceEvenly,
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    AnalogStickCanvas(modifier = Modifier.size(135.dp), accent = palette.accent) { x, y ->
                        leftX = (x * 32767f).roundToInt(); leftY = (-y * 32767f).roundToInt()
                    }
                    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            HoldBtn("BOOST", 74.dp, 46.dp, palette) { setBit(VeyraButtons.LEFT_SHOULDER, it) }
                            HoldBtn("WARP", 74.dp, 46.dp, palette) { setBit(VeyraButtons.NORTH_Y, it) }
                            HoldBtn("SCAN", 74.dp, 46.dp, palette) { setBit(VeyraButtons.WEST_X, it) }
                        }
                        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            HoldBtn("SHLD", 74.dp, 46.dp, palette) { setBit(VeyraButtons.EAST_B, it) }
                            HoldBtn("FIRE", 74.dp, 46.dp, palette) { rightTrigger = if (it) 255 else 0 }
                            HoldBtn("LOCK", 74.dp, 46.dp, palette) { leftTrigger = if (it) 255 else 0 }
                        }
                    }
                    AnalogStickCanvas(modifier = Modifier.size(135.dp), accent = palette.secondary) { x, y ->
                        rightX = (x * 32767f).roundToInt(); rightY = (-y * 32767f).roundToInt()
                    }
                }

                VeyraModes.CUSTOM -> Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceEvenly,
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    AnalogStickCanvas(modifier = Modifier.size(140.dp), accent = palette.accent) { x, y ->
                        leftX = (x * 32767f).roundToInt(); leftY = (-y * 32767f).roundToInt()
                    }
                    Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                        if (customControls.isEmpty()) {
                            Text("Add controls in Desktop Studio & tap Sync Layout in Opts.", color = palette.text, fontSize = 12.sp)
                        } else customControls.filter { it.kind != "stick" }.forEach { ctrl ->
                            HoldBtn(ctrl.label, 84.dp, 58.dp, palette) { pressed ->
                                when (ctrl.binding) {
                                    "RIGHT_TRIGGER" -> rightTrigger = if (pressed) 255 else 0
                                    "LEFT_TRIGGER" -> leftTrigger = if (pressed) 255 else 0
                                    else -> setBit(VeyraButtons.maskFromName(ctrl.binding), pressed)
                                }
                            }
                        }
                    }
                }

                else -> Column(modifier = Modifier.fillMaxSize(), verticalArrangement = Arrangement.SpaceBetween) {
                    Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
                        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            HoldBtn("LT", 74.dp, 36.dp, palette) { leftTrigger = if (it) 255 else 0 }
                            HoldBtn("LB", 74.dp, 36.dp, palette) { setBit(VeyraButtons.LEFT_SHOULDER, it) }
                        }
                        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            HoldBtn("BACK", 64.dp, 32.dp, palette) { setBit(VeyraButtons.BACK, it) }
                            HoldBtn("START", 64.dp, 32.dp, palette) { setBit(VeyraButtons.START, it) }
                        }
                        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            HoldBtn("RB", 74.dp, 36.dp, palette) { setBit(VeyraButtons.RIGHT_SHOULDER, it) }
                            HoldBtn("RT", 74.dp, 36.dp, palette) { rightTrigger = if (it) 255 else 0 }
                        }
                    }
                    Row(modifier = Modifier.fillMaxWidth().weight(1f), horizontalArrangement = Arrangement.SpaceEvenly, verticalAlignment = Alignment.CenterVertically) {
                        AnalogStickCanvas(modifier = Modifier.size(138.dp), accent = palette.accent) { x, y ->
                            leftX = (x * 32767f).roundToInt(); leftY = (-y * 32767f).roundToInt()
                        }
                        Column(horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(3.dp)) {
                            HoldBtn("▲", 44.dp, 44.dp, palette) { setBit(VeyraButtons.DPAD_UP, it) }
                            Row(horizontalArrangement = Arrangement.spacedBy(3.dp)) {
                                HoldBtn("◀", 44.dp, 44.dp, palette) { setBit(VeyraButtons.DPAD_LEFT, it) }
                                Spacer(Modifier.size(44.dp))
                                HoldBtn("▶", 44.dp, 44.dp, palette) { setBit(VeyraButtons.DPAD_RIGHT, it) }
                            }
                            HoldBtn("▼", 44.dp, 44.dp, palette) { setBit(VeyraButtons.DPAD_DOWN, it) }
                        }
                        AnalogStickCanvas(modifier = Modifier.size(120.dp), accent = palette.secondary) { x, y ->
                            rightX = (x * 32767f).roundToInt(); rightY = (-y * 32767f).roundToInt()
                        }
                        Column(horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(3.dp)) {
                            HoldCircle("Y", Color(0xFFF59E0B), palette) { setBit(VeyraButtons.NORTH_Y, it) }
                            Row(horizontalArrangement = Arrangement.spacedBy(36.dp)) {
                                HoldCircle("X", Color(0xFF3B82F6), palette) { setBit(VeyraButtons.WEST_X, it) }
                                HoldCircle("B", Color(0xFFEF4444), palette) { setBit(VeyraButtons.EAST_B, it) }
                            }
                            HoldCircle("A", Color(0xFF22C55E), palette) { setBit(VeyraButtons.SOUTH_A, it) }
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun SmallPill(label: String, selected: Boolean, accent: Color, danger: Boolean = false, onClick: () -> Unit) {
    val bg = when {
        danger -> Color(0xFF7F1D1D)
        selected -> accent
        else -> Color(0xFF1E293B)
    }
    Box(modifier = Modifier.clip(RoundedCornerShape(6.dp)).background(bg).clickable(onClick = onClick).padding(horizontal = 8.dp, vertical = 4.dp)) {
        Text(label, color = Color.White, fontSize = 11.sp, fontWeight = FontWeight.Medium)
    }
}

@Composable
private fun HoldBtn(label: String, width: Dp, height: Dp, palette: VeyraPalette, onPressed: (Boolean) -> Unit) {
    var pressed by remember { mutableStateOf(false) }
    Box(
        contentAlignment = Alignment.Center,
        modifier = Modifier.width(width).height(height).clip(RoundedCornerShape(10.dp))
            .background(if (pressed) palette.accent else palette.panel)
            .border(1.dp, if (pressed) palette.secondary else Color(0xFF334155), RoundedCornerShape(10.dp))
            .pointerInput(Unit) {
                awaitEachGesture {
                    awaitFirstDown(requireUnconsumed = false)
                    pressed = true; onPressed(true)
                    try { waitForUpOrCancellation() } finally { pressed = false; onPressed(false) }
                }
            },
    ) { Text(label, color = palette.text, fontSize = 12.sp, fontWeight = FontWeight.SemiBold) }
}

@Composable
private fun HoldCircle(label: String, accent: Color, palette: VeyraPalette, onPressed: (Boolean) -> Unit) {
    var pressed by remember { mutableStateOf(false) }
    Box(
        contentAlignment = Alignment.Center,
        modifier = Modifier.size(50.dp).clip(CircleShape)
            .background(if (pressed) accent else palette.panel)
            .border(2.dp, accent.copy(alpha = if (pressed) 1f else 0.7f), CircleShape)
            .pointerInput(Unit) {
                awaitEachGesture {
                    awaitFirstDown(requireUnconsumed = false)
                    pressed = true; onPressed(true)
                    try { waitForUpOrCancellation() } finally { pressed = false; onPressed(false) }
                }
            },
    ) { Text(label, color = Color.White, fontSize = 15.sp, fontWeight = FontWeight.Bold) }
}

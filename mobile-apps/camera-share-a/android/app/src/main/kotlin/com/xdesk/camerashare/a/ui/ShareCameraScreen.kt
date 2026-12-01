package com.xdesk.camerashare.a.ui

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.lifecycle.viewmodel.compose.viewModel
import com.xdesk.camerashare.a.service.Resolution
import com.xdesk.camerashare.a.service.StreamState
import com.xdesk.camerashare.a.vm.Device
import com.xdesk.camerashare.a.vm.ShareCameraViewModel

@Composable
fun DeviceListScreen(
    onDeviceSelected: (Device) -> Unit,
    vm: ShareCameraViewModel = viewModel()
) {
    val devices by vm.devices.collectAsState()

    Column(
        modifier = Modifier
            .fillMaxSize()
            .padding(16.dp)
    ) {
        Text(
            text = "选择目标设备",
            style = MaterialTheme.typography.headlineSmall,
            modifier = Modifier.padding(bottom = 16.dp)
        )

        if (devices.isEmpty()) {
            Box(
                modifier = Modifier.fillMaxSize(),
                contentAlignment = Alignment.Center
            ) {
                Text("没有在线设备", color = MaterialTheme.colorScheme.onSurfaceVariant)
            }
        } else {
            LazyColumn(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                items(devices) { device ->
                    DeviceCard(device = device, onClick = { onDeviceSelected(device) })
                }
            }
        }
    }
}

@Composable
fun DeviceCard(device: Device, onClick: () -> Unit) {
    Card(
        modifier = Modifier
            .fillMaxWidth()
            .clickable(enabled = device.online, onClick = onClick),
        colors = CardDefaults.cardColors(
            containerColor = if (device.online)
                MaterialTheme.colorScheme.primaryContainer
            else
                MaterialTheme.colorScheme.surfaceVariant
        )
    ) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(16.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.SpaceBetween
        ) {
            Column {
                Text(
                    text = device.deviceName,
                    fontWeight = FontWeight.Bold,
                    style = MaterialTheme.typography.bodyLarge
                )
                Text(
                    text = device.deviceId,
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant
                )
            }
            Badge(
                containerColor = if (device.online)
                    MaterialTheme.colorScheme.primary
                else
                    MaterialTheme.colorScheme.outline
            ) {
                Text(if (device.online) "在线" else "离线")
            }
        }
    }
}

@Composable
fun ShareCameraScreen(
    targetDevice: Device,
    onBack: () -> Unit,
    vm: ShareCameraViewModel = viewModel()
) {
    val uiState by vm.uiState.collectAsState()
    var showResolutionDialog by remember { mutableStateOf(false) }

    // 错误提示
    uiState.error?.let { error ->
        AlertDialog(
            onDismissRequest = { vm.clearError() },
            title = { Text("错误") },
            text = { Text(error) },
            confirmButton = {
                TextButton(onClick = { vm.clearError() }) { Text("确定") }
            }
        )
    }

    // 分辨率选择对话框
    if (showResolutionDialog) {
        AlertDialog(
            onDismissRequest = { showResolutionDialog = false },
            title = { Text("选择分辨率") },
            text = {
                Column {
                    Resolution.entries.forEach { resolution ->
                        Row(
                            verticalAlignment = Alignment.CenterVertically,
                            modifier = Modifier
                                .fillMaxWidth()
                                .clickable {
                                    vm.setResolution(resolution)
                                    showResolutionDialog = false
                                }
                                .padding(vertical = 8.dp)
                        ) {
                            RadioButton(
                                selected = uiState.selectedResolution == resolution,
                                onClick = {
                                    vm.setResolution(resolution)
                                    showResolutionDialog = false
                                }
                            )
                            Text("${resolution.width}x${resolution.height}")
                        }
                    }
                }
            },
            confirmButton = {}
        )
    }

    Column(
        modifier = Modifier
            .fillMaxSize()
            .padding(16.dp)
    ) {
        // 顶部返回 + 标题
        Row(
            verticalAlignment = Alignment.CenterVertically,
            modifier = Modifier.padding(bottom = 16.dp)
        ) {
            TextButton(onClick = onBack) { Text("← 返回") }
            Spacer(Modifier.width(8.dp))
            Text(
                text = "共享到：${targetDevice.deviceName}",
                style = MaterialTheme.typography.headlineSmall
            )
        }

        // 状态卡片
        Card(
            modifier = Modifier
                .fillMaxWidth()
                .padding(bottom = 16.dp)
        ) {
            Column(modifier = Modifier.padding(16.dp)) {
                Text("状态", style = MaterialTheme.typography.labelMedium)
                Text(
                    text = when (uiState.streamState) {
                        StreamState.IDLE -> "未开始"
                        StreamState.CONNECTING -> "正在连接..."
                        StreamState.STREAMING -> "🟢 正在共享"
                        StreamState.STOPPED -> "已停止"
                        StreamState.FAILED -> "❌ 连接失败"
                    },
                    style = MaterialTheme.typography.bodyLarge,
                    fontWeight = FontWeight.Bold
                )

                if (uiState.streamState == StreamState.STREAMING) {
                    Spacer(Modifier.height(8.dp))
                    Divider()
                    Spacer(Modifier.height(8.dp))
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.SpaceEvenly
                    ) {
                        StatItem(label = "码率", value = "${uiState.bitrateStats.currentBitrate} kbps")
                        StatItem(label = "延迟", value = "${uiState.bitrateStats.rtt} ms")
                        StatItem(label = "帧率", value = "${uiState.bitrateStats.fps} fps")
                    }
                }
            }
        }

        // 分辨率选择（仅在未共享时可修改）
        if (uiState.streamState == StreamState.IDLE || uiState.streamState == StreamState.STOPPED) {
            OutlinedButton(
                onClick = { showResolutionDialog = true },
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(bottom = 8.dp)
            ) {
                Text("分辨率: ${uiState.selectedResolution.width}x${uiState.selectedResolution.height}")
            }
        }

        Spacer(Modifier.weight(1f))

        // 切换摄像头按钮（仅在共享中显示）
        if (uiState.streamState == StreamState.STREAMING) {
            OutlinedButton(
                onClick = { vm.switchCamera() },
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(bottom = 8.dp)
            ) {
                Text(
                    if (uiState.currentCamera == 0) "切换到前摄像头" else "切换到后摄像头"
                )
            }
        }

        // 主操作按钮
        Button(
            onClick = {
                when (uiState.streamState) {
                    StreamState.IDLE, StreamState.STOPPED, StreamState.FAILED ->
                        vm.startSharing(targetDevice.deviceId)
                    StreamState.STREAMING, StreamState.CONNECTING ->
                        vm.stopSharing()
                }
            },
            modifier = Modifier.fillMaxWidth(),
            colors = ButtonDefaults.buttonColors(
                containerColor = if (uiState.streamState == StreamState.STREAMING)
                    MaterialTheme.colorScheme.error
                else
                    MaterialTheme.colorScheme.primary
            )
        ) {
            Text(
                text = when (uiState.streamState) {
                    StreamState.IDLE, StreamState.STOPPED, StreamState.FAILED -> "启动共享"
                    StreamState.CONNECTING -> "连接中..."
                    StreamState.STREAMING -> "停止共享"
                }
            )
        }
    }
}

@Composable
fun StatItem(label: String, value: String) {
    Column(horizontalAlignment = Alignment.CenterHorizontally) {
        Text(label, style = MaterialTheme.typography.labelSmall)
        Text(value, style = MaterialTheme.typography.bodyMedium, fontWeight = FontWeight.Bold)
    }
}

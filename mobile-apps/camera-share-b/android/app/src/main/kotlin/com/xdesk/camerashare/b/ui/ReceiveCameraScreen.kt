package com.xdesk.camerashare.b.ui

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
import com.xdesk.camerashare.b.service.ReceiveState
import com.xdesk.camerashare.b.vm.Device
import com.xdesk.camerashare.b.vm.ReceiveCameraViewModel

@Composable
fun DeviceListScreen(
    onDeviceSelected: (Device) -> Unit,
    vm: ReceiveCameraViewModel = viewModel()
) {
    val devices by vm.devices.collectAsState()

    Column(
        modifier = Modifier
            .fillMaxSize()
            .padding(16.dp)
    ) {
        Text(
            text = "选择源设备",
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
                Text(device.deviceName, fontWeight = FontWeight.Bold)
                Text(device.deviceId, style = MaterialTheme.typography.bodySmall)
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
fun ReceiveCameraScreen(
    senderDevice: Device,
    onBack: () -> Unit,
    vm: ReceiveCameraViewModel = viewModel()
) {
    val uiState by vm.uiState.collectAsState()

    // 错误弹窗
    uiState.error?.let { error ->
        AlertDialog(
            onDismissRequest = { vm.clearError() },
            title = { Text("提示") },
            text = { Text(error) },
            confirmButton = {
                TextButton(onClick = { vm.clearError() }) { Text("确定") }
            }
        )
    }

    Column(
        modifier = Modifier
            .fillMaxSize()
            .padding(16.dp)
    ) {
        // 顶部
        Row(
            verticalAlignment = Alignment.CenterVertically,
            modifier = Modifier.padding(bottom = 16.dp)
        ) {
            TextButton(onClick = onBack) { Text("← 返回") }
            Spacer(Modifier.width(8.dp))
            Text(
                text = "接收来自：${senderDevice.deviceName}",
                style = MaterialTheme.typography.headlineSmall
            )
        }

        // Xposed 状态
        Card(
            modifier = Modifier
                .fillMaxWidth()
                .padding(bottom = 8.dp),
            colors = CardDefaults.cardColors(
                containerColor = if (uiState.isXposedActive)
                    MaterialTheme.colorScheme.primaryContainer
                else
                    MaterialTheme.colorScheme.errorContainer
            )
        ) {
            Row(
                modifier = Modifier.padding(12.dp),
                verticalAlignment = Alignment.CenterVertically
            ) {
                Text(
                    text = if (uiState.isXposedActive) "✅ Xposed 已激活" else "❌ Xposed 未激活",
                    fontWeight = FontWeight.Bold
                )
                if (!uiState.isXposedActive) {
                    Spacer(Modifier.width(8.dp))
                    Text(
                        "请启用模块后重启手机",
                        style = MaterialTheme.typography.bodySmall
                    )
                }
            }
        }

        // 接收状态卡片
        Card(
            modifier = Modifier
                .fillMaxWidth()
                .padding(bottom = 16.dp)
        ) {
            Column(modifier = Modifier.padding(16.dp)) {
                Text("状态", style = MaterialTheme.typography.labelMedium)
                Text(
                    text = when (uiState.receiveState) {
                        ReceiveState.IDLE -> "未开始"
                        ReceiveState.WAITING -> "等待 A 端连接..."
                        ReceiveState.CONNECTING -> "正在建立连接..."
                        ReceiveState.RECEIVING -> "🟢 正在接收摄像头"
                        ReceiveState.STOPPED -> "已停止"
                        ReceiveState.FAILED -> "❌ 连接失败"
                    },
                    fontWeight = FontWeight.Bold,
                    style = MaterialTheme.typography.bodyLarge
                )

                if (uiState.receiveState == ReceiveState.RECEIVING) {
                    Spacer(Modifier.height(8.dp))
                    Text(
                        text = "虚拟摄像头已就绪，微信等应用可正常使用摄像头",
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant
                    )
                }
            }
        }

        Spacer(Modifier.weight(1f))

        // 切换摄像头
        if (uiState.receiveState == ReceiveState.RECEIVING) {
            OutlinedButton(
                onClick = { vm.switchCamera() },
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(bottom = 8.dp)
            ) {
                Text(
                    if (uiState.currentFacing == 0) "切换到前摄像头" else "切换到后摄像头"
                )
            }
        }

        // 主操作按钮
        Button(
            onClick = {
                when (uiState.receiveState) {
                    ReceiveState.IDLE, ReceiveState.STOPPED, ReceiveState.FAILED ->
                        vm.startReceiving(senderDevice.deviceId)
                    ReceiveState.RECEIVING, ReceiveState.WAITING, ReceiveState.CONNECTING ->
                        vm.stopReceiving()
                }
            },
            modifier = Modifier.fillMaxWidth(),
            enabled = uiState.isXposedActive || uiState.receiveState != ReceiveState.IDLE,
            colors = ButtonDefaults.buttonColors(
                containerColor = if (uiState.receiveState == ReceiveState.RECEIVING)
                    MaterialTheme.colorScheme.error
                else
                    MaterialTheme.colorScheme.primary
            )
        ) {
            Text(
                text = when (uiState.receiveState) {
                    ReceiveState.IDLE, ReceiveState.STOPPED, ReceiveState.FAILED -> "开始接收"
                    ReceiveState.WAITING -> "等待中..."
                    ReceiveState.CONNECTING -> "连接中..."
                    ReceiveState.RECEIVING -> "停止接收"
                }
            )
        }
    }
}

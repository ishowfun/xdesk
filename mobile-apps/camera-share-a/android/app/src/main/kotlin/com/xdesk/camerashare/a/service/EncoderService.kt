package com.xdesk.camerashare.a.service

import android.media.MediaCodec
import android.media.MediaCodecInfo
import android.media.MediaFormat
import android.os.Bundle
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import timber.log.Timber

data class BitrateStats(
    val currentBitrate: Int,  // kbps
    val rtt: Int,             // ms
    val packetLoss: Float,    // %
    val fps: Int
)

interface EncodedDataListener {
    fun onEncodedData(data: ByteArray, timestamp: Long, isKeyFrame: Boolean)
    fun onError(error: String)
}

class EncoderService(
    private val width: Int = 640,
    private val height: Int = 480,
    private val fps: Int = 30
) {
    private var mediaCodec: MediaCodec? = null
    private val listeners = mutableListOf<EncodedDataListener>()

    private var targetBitrate = 500  // kbps 初始值

    private val _bitrateStats = MutableStateFlow(
        BitrateStats(currentBitrate = targetBitrate, rtt = 0, packetLoss = 0f, fps = fps)
    )
    val bitrateStats: StateFlow<BitrateStats> = _bitrateStats

    private val _isEncoding = MutableStateFlow(false)
    val isEncoding: StateFlow<Boolean> = _isEncoding

    // 初始化并启动编码器
    fun start() {
        Timber.d("Starting encoder: ${width}x${height}@${fps}fps bitrate=${targetBitrate}kbps")
        try {
            val format = MediaFormat.createVideoFormat("video/avc", width, height).apply {
                setInteger(
                    MediaFormat.KEY_COLOR_FORMAT,
                    MediaCodecInfo.CodecCapabilities.COLOR_FormatYUV420SemiPlanar
                )
                setInteger(MediaFormat.KEY_BIT_RATE, targetBitrate * 1000)
                setInteger(MediaFormat.KEY_FRAME_RATE, fps)
                setInteger(MediaFormat.KEY_I_FRAME_INTERVAL, 1)
            }

            mediaCodec = MediaCodec.createEncoderByType("video/avc").apply {
                configure(format, null, null, MediaCodec.CONFIGURE_FLAG_ENCODE)
                start()
            }

            _isEncoding.value = true
        } catch (e: Exception) {
            Timber.e(e, "Failed to start encoder")
            listeners.forEach { it.onError("Encoder init failed: ${e.message}") }
        }
    }

    // 编码一帧 YUV 数据
    fun encode(frame: CameraFrame) {
        val codec = mediaCodec ?: return

        try {
            val inputBufferIndex = codec.dequeueInputBuffer(10_000)
            if (inputBufferIndex >= 0) {
                val inputBuffer = codec.getInputBuffer(inputBufferIndex) ?: return
                inputBuffer.clear()
                inputBuffer.put(frame.data)
                codec.queueInputBuffer(
                    inputBufferIndex,
                    0,
                    frame.data.size,
                    frame.timestamp * 1000,
                    0
                )
            }

            // 读取编码输出
            val info = MediaCodec.BufferInfo()
            var outputIndex = codec.dequeueOutputBuffer(info, 10_000)
            while (outputIndex >= 0) {
                val outputBuffer = codec.getOutputBuffer(outputIndex) ?: break
                val encodedData = ByteArray(info.size)
                outputBuffer.get(encodedData)

                val isKeyFrame = (info.flags and MediaCodec.BUFFER_FLAG_KEY_FRAME) != 0
                listeners.forEach { it.onEncodedData(encodedData, info.presentationTimeUs, isKeyFrame) }

                codec.releaseOutputBuffer(outputIndex, false)
                outputIndex = codec.dequeueOutputBuffer(info, 0)
            }
        } catch (e: Exception) {
            Timber.e(e, "Encoding error")
            listeners.forEach { it.onError("Encoding error: ${e.message}") }
        }
    }

    // 更新网络状态，自动调整码率
    fun updateNetworkStats(rtt: Int, packetLoss: Float) {
        val prev = targetBitrate

        targetBitrate = when {
            packetLoss > 2f -> maxOf(300, targetBitrate - 100)
            rtt > 100       -> maxOf(300, targetBitrate - 50)
            rtt < 50 && packetLoss < 1f -> minOf(1500, targetBitrate + 50)
            else -> targetBitrate
        }

        if (targetBitrate != prev) {
            Timber.d("Bitrate: $prev → $targetBitrate kbps (rtt=$rtt ms, loss=$packetLoss%)")
            applyBitrateChange()
        }

        _bitrateStats.value = BitrateStats(
            currentBitrate = targetBitrate,
            rtt = rtt,
            packetLoss = packetLoss,
            fps = fps
        )
    }

    private fun applyBitrateChange() {
        val codec = mediaCodec ?: return
        try {
            val params = Bundle().apply {
                putInt(MediaCodec.PARAMETER_KEY_VIDEO_BITRATE, targetBitrate * 1000)
            }
            codec.setParameters(params)
        } catch (e: Exception) {
            Timber.e(e, "Failed to update bitrate")
        }
    }

    fun addListener(listener: EncodedDataListener) = listeners.add(listener)
    fun removeListener(listener: EncodedDataListener) = listeners.remove(listener)

    fun stop() {
        try {
            mediaCodec?.stop()
            mediaCodec?.release()
            mediaCodec = null
            _isEncoding.value = false
            Timber.d("Encoder stopped")
        } catch (e: Exception) {
            Timber.e(e, "Error stopping encoder")
        }
    }
}

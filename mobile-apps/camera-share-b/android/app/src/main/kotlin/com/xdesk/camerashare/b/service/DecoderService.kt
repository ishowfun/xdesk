package com.xdesk.camerashare.b.service

import android.media.MediaCodec
import android.media.MediaFormat
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import timber.log.Timber

data class DecodedFrame(
    val data: ByteArray,
    val width: Int,
    val height: Int,
    val timestamp: Long
)

interface DecodedFrameListener {
    fun onFrameDecoded(frame: DecodedFrame)
    fun onError(error: String)
}

class DecoderService(
    private val width: Int = 640,
    private val height: Int = 480
) {
    private var mediaCodec: MediaCodec? = null
    private val listeners = mutableListOf<DecodedFrameListener>()

    private val _isDecoding = MutableStateFlow(false)
    val isDecoding: StateFlow<Boolean> = _isDecoding

    fun start() {
        Timber.d("Starting decoder: ${width}x${height}")
        try {
            val format = MediaFormat.createVideoFormat("video/avc", width, height).apply {
                setInteger(MediaFormat.KEY_MAX_INPUT_SIZE, width * height)
            }
            mediaCodec = MediaCodec.createDecoderByType("video/avc").apply {
                configure(format, null, null, 0)
                start()
            }
            _isDecoding.value = true
        } catch (e: Exception) {
            Timber.e(e, "Failed to start decoder")
            listeners.forEach { it.onError("Decoder init failed: ${e.message}") }
        }
    }

    // 输入一段 H264 数据
    fun decode(data: ByteArray, timestamp: Long) {
        val codec = mediaCodec ?: return
        try {
            val inputIndex = codec.dequeueInputBuffer(10_000)
            if (inputIndex >= 0) {
                val inputBuffer = codec.getInputBuffer(inputIndex) ?: return
                inputBuffer.clear()
                inputBuffer.put(data)
                codec.queueInputBuffer(inputIndex, 0, data.size, timestamp, 0)
            }

            val info = MediaCodec.BufferInfo()
            var outputIndex = codec.dequeueOutputBuffer(info, 10_000)
            while (outputIndex >= 0) {
                val outputBuffer = codec.getOutputBuffer(outputIndex) ?: break
                val decoded = ByteArray(info.size)
                outputBuffer.get(decoded)

                val frame = DecodedFrame(
                    data = decoded,
                    width = width,
                    height = height,
                    timestamp = info.presentationTimeUs / 1000
                )
                listeners.forEach { it.onFrameDecoded(frame) }

                codec.releaseOutputBuffer(outputIndex, false)
                outputIndex = codec.dequeueOutputBuffer(info, 0)
            }
        } catch (e: Exception) {
            Timber.e(e, "Decoding error")
            listeners.forEach { it.onError("Decoding error: ${e.message}") }
        }
    }

    fun addListener(listener: DecodedFrameListener) = listeners.add(listener)
    fun removeListener(listener: DecodedFrameListener) = listeners.remove(listener)

    fun stop() {
        try {
            mediaCodec?.stop()
            mediaCodec?.release()
            mediaCodec = null
            _isDecoding.value = false
            Timber.d("Decoder stopped")
        } catch (e: Exception) {
            Timber.e(e, "Error stopping decoder")
        }
    }
}

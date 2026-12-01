package com.xdesk.camerashare.b.service

import android.hardware.camera2.CameraCharacteristics
import timber.log.Timber
import java.util.concurrent.locks.ReentrantReadWriteLock
import kotlin.concurrent.read
import kotlin.concurrent.write

/**
 * 虚拟摄像头帧缓冲
 * 线程安全，Xposed Hook 从此读取帧数据返回给应用
 */
object VirtualCamera {

    private val lock = ReentrantReadWriteLock()

    // 当前帧数据
    private var currentFrameData: ByteArray? = null
    private var currentFrameWidth: Int = 640
    private var currentFrameHeight: Int = 480
    private var currentFrameTimestamp: Long = 0L

    // 虚拟摄像头当前朝向（0=后摄, 1=前摄）
    @Volatile
    private var activeFacing: Int = CameraCharacteristics.LENS_FACING_BACK

    // 是否已经在接收流
    @Volatile
    var isReceiving: Boolean = false
        private set

    /**
     * 写入新的 YUV 帧（由 DecoderService 调用）
     */
    fun writeFrame(frame: DecodedFrame) {
        lock.write {
            currentFrameData = frame.data.copyOf()
            currentFrameWidth = frame.width
            currentFrameHeight = frame.height
            currentFrameTimestamp = frame.timestamp
        }
    }

    /**
     * 读取当前帧（由 Xposed Hook 调用）
     * 若无帧数据返回 null
     */
    fun readFrame(): DecodedFrame? {
        return lock.read {
            val data = currentFrameData ?: return@read null
            DecodedFrame(
                data = data.copyOf(),
                width = currentFrameWidth,
                height = currentFrameHeight,
                timestamp = currentFrameTimestamp
            )
        }
    }

    /**
     * 切换虚拟摄像头朝向
     * 注意：前后摄实际上都返回同一路视频源（A端的摄像头画面）
     */
    fun setActiveFacing(facing: Int) {
        activeFacing = facing
        Timber.d("VirtualCamera facing set to $facing")
    }

    fun getActiveFacing(): Int = activeFacing

    fun hasFrame(): Boolean = lock.read { currentFrameData != null }

    fun start() {
        isReceiving = true
        Timber.d("VirtualCamera started")
    }

    fun stop() {
        lock.write {
            currentFrameData = null
            isReceiving = false
        }
        Timber.d("VirtualCamera stopped")
    }

    /**
     * 获取虚拟摄像头支持的分辨率列表
     * 返回给 Xposed Hook，用于响应 CameraCharacteristics 查询
     */
    fun getSupportedResolutions(): List<Pair<Int, Int>> {
        return listOf(
            Pair(640, 480),
            Pair(1280, 720)
        )
    }

    fun getCurrentWidth(): Int = lock.read { currentFrameWidth }
    fun getCurrentHeight(): Int = lock.read { currentFrameHeight }
}

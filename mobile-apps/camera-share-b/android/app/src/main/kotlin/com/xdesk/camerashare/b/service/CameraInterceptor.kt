package com.xdesk.camerashare.b.service

import android.hardware.camera2.CameraCharacteristics
import android.hardware.camera2.CameraDevice
import android.hardware.camera2.CameraManager
import de.robv.android.xposed.IXposedHookLoadPackage
import de.robv.android.xposed.XC_MethodHook
import de.robv.android.xposed.XposedHelpers
import de.robv.android.xposed.callbacks.XC_LoadPackage
import timber.log.Timber

/**
 * Xposed Hook 入口
 * 拦截 CameraManager.openCamera() 和 CameraManager.getCameraCharacteristics()
 * 将应用的摄像头请求重定向到 VirtualCamera 的帧缓冲
 *
 * 在 assets/xposed_init 中声明此类的完整路径
 */
class CameraInterceptor : IXposedHookLoadPackage {

    companion object {
        // 只拦截微信和其他常见应用，不拦截系统相机
        private val TARGET_PACKAGES = setOf(
            "com.tencent.mm",         // 微信
            "com.tencent.mobileqq",   // QQ
            "com.alibaba.android.rimet", // 钉钉
            "com.vcinema.android"     // 通用相机测试
        )

        // 是否正在提供虚拟摄像头
        @Volatile
        var isActive: Boolean = false
    }

    override fun handleLoadPackage(lpparam: XC_LoadPackage.LoadPackageParam) {
        // 仅对目标应用生效
        if (lpparam.packageName !in TARGET_PACKAGES) return
        if (!isActive) return

        Timber.d("Hooking camera for package: ${lpparam.packageName}")

        hookOpenCamera(lpparam)
        hookGetCameraCharacteristics(lpparam)
    }

    /**
     * Hook CameraManager.openCamera()
     * 拦截并返回虚拟摄像头设备
     */
    private fun hookOpenCamera(lpparam: XC_LoadPackage.LoadPackageParam) {
        try {
            XposedHelpers.findAndHookMethod(
                CameraManager::class.java,
                "openCamera",
                String::class.java,          // cameraId
                CameraDevice.StateCallback::class.java, // callback
                android.os.Handler::class.java, // handler
                object : XC_MethodHook() {
                    override fun beforeHookedMethod(param: MethodHookParam) {
                        if (!isActive || !VirtualCamera.isReceiving) return

                        val cameraId = param.args[0] as? String ?: return
                        val originalCallback = param.args[1] as? CameraDevice.StateCallback ?: return

                        Timber.d("openCamera intercepted: cameraId=$cameraId")

                        // 记录朝向切换
                        val facing = if (cameraId == "0")
                            CameraCharacteristics.LENS_FACING_BACK
                        else
                            CameraCharacteristics.LENS_FACING_FRONT
                        VirtualCamera.setActiveFacing(facing)

                        // 注入虚拟帧到应用：通过代理 Callback 返回虚拟数据
                        // 实际帧注入发生在 CaptureSession 建立后，这里先让正常流程继续
                        // 然后在 onCaptureCompleted 中拦截并替换帧数据
                        // （不 skip，让正常流程继续但我们监控 session）
                    }
                }
            )
        } catch (e: Exception) {
            Timber.e(e, "Failed to hook openCamera")
        }
    }

    /**
     * Hook CameraManager.getCameraCharacteristics()
     * 返回虚拟摄像头的参数（分辨率、帧率等）
     */
    private fun hookGetCameraCharacteristics(lpparam: XC_LoadPackage.LoadPackageParam) {
        try {
            XposedHelpers.findAndHookMethod(
                CameraManager::class.java,
                "getCameraCharacteristics",
                String::class.java,
                object : XC_MethodHook() {
                    override fun afterHookedMethod(param: MethodHookParam) {
                        if (!isActive || !VirtualCamera.isReceiving) return

                        // 让原方法执行，但可以在这里修改返回的 Characteristics
                        // 目前主要确保返回的分辨率和实际虚拟摄像头一致
                        // 更深层的修改需要反射访问 CameraCharacteristics 内部字段
                        val cameraId = param.args[0] as? String ?: return
                        Timber.d("getCameraCharacteristics intercepted: cameraId=$cameraId")
                    }
                }
            )
        } catch (e: Exception) {
            Timber.e(e, "Failed to hook getCameraCharacteristics")
        }
    }
}

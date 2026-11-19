#ifndef XDESK_CORE_H
#define XDESK_CORE_H

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

// 不透明句柄类型
typedef struct CaptureHandle CaptureHandle;
typedef struct InjectorHandle InjectorHandle;

// 屏幕信息
typedef struct {
    uint32_t width;
    uint32_t height;
    float scale_factor;
    uint32_t refresh_rate;
} CScreenInfo;

// 错误码
typedef enum {
    XDESK_SUCCESS = 0,
    XDESK_PLATFORM_NOT_SUPPORTED = 1,
    XDESK_CAPTURE_ERROR = 2,
    XDESK_INPUT_ERROR = 3,
    XDESK_NULL_POINTER = 4,
    XDESK_OTHER_ERROR = 99,
} CErrorCode;

// ===== 屏幕捕获 API =====

/**
 * 创建屏幕捕获器
 * @return 捕获器句柄，失败返回 NULL
 */
CaptureHandle* xdesk_create_capturer(void);

/**
 * 启动屏幕捕获
 * @param handle 捕获器句柄
 * @return 错误码
 */
CErrorCode xdesk_capturer_start(CaptureHandle* handle);

/**
 * 停止屏幕捕获
 * @param handle 捕获器句柄
 * @return 错误码
 */
CErrorCode xdesk_capturer_stop(CaptureHandle* handle);

/**
 * 获取屏幕信息
 * @param handle 捕获器句柄
 * @param out_info 输出参数，屏幕信息
 * @return 错误码
 */
CErrorCode xdesk_capturer_get_screen_info(CaptureHandle* handle, CScreenInfo* out_info);

/**
 * 销毁屏幕捕获器
 * @param handle 捕获器句柄
 */
void xdesk_destroy_capturer(CaptureHandle* handle);

// ===== 输入注入 API =====

/**
 * 创建输入注入器
 * @return 注入器句柄，失败返回 NULL
 */
InjectorHandle* xdesk_create_injector(void);

/**
 * 注入鼠标移动事件
 * @param handle 注入器句柄
 * @param x X 坐标
 * @param y Y 坐标
 * @return 错误码
 */
CErrorCode xdesk_inject_mouse_move(InjectorHandle* handle, float x, float y);

/**
 * 注入键盘按下事件
 * @param handle 注入器句柄
 * @param key_code 键码
 * @return 错误码
 */
CErrorCode xdesk_inject_key_down(InjectorHandle* handle, uint32_t key_code);

/**
 * 销毁输入注入器
 * @param handle 注入器句柄
 */
void xdesk_destroy_injector(InjectorHandle* handle);

// ===== 版本信息 =====

/**
 * 获取库版本字符串
 * @return 版本字符串（静态内存，无需释放）
 */
const char* xdesk_version(void);

#ifdef __cplusplus
}
#endif

#endif // XDESK_CORE_H

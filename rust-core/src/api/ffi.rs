// C FFI 接口
// 为桌面客户端（Tauri）和 Android 客户端（Kotlin/JNI）提供 C 兼容的函数

use std::os::raw::{c_char, c_float};
use std::ptr;

use crate::{ScreenCapture, InputInjector, MouseEvent, KeyEvent, MouseEventType, KeyEventType};

// 不透明指针类型
#[repr(C)]
pub struct CaptureHandle {
    _private: [u8; 0],
}

#[repr(C)]
pub struct InjectorHandle {
    _private: [u8; 0],
}

// 屏幕信息（C 兼容结构体）
#[repr(C)]
pub struct CScreenInfo {
    pub width: u32,
    pub height: u32,
    pub scale_factor: c_float,
    pub refresh_rate: u32,
}

// 错误码
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CErrorCode {
    Success = 0,
    PlatformNotSupported = 1,
    CaptureError = 2,
    InputError = 3,
    NullPointer = 4,
    Other = 99,
}

// ===== 屏幕捕获 FFI =====

/// 创建屏幕捕获器
/// 返回: 捕获器句柄，失败返回 NULL
#[no_mangle]
pub extern "C" fn xdesk_create_capturer() -> *mut CaptureHandle {
    match crate::capture::create_capturer() {
        Ok(capturer) => Box::into_raw(Box::new(capturer)) as *mut CaptureHandle,
        Err(e) => {
            eprintln!("Failed to create capturer: {}", e);
            ptr::null_mut()
        }
    }
}

/// 启动屏幕捕获
#[no_mangle]
pub extern "C" fn xdesk_capturer_start(handle: *mut CaptureHandle) -> CErrorCode {
    if handle.is_null() {
        return CErrorCode::NullPointer;
    }

    let capturer = unsafe { &mut *(handle as *mut Box<dyn ScreenCapture>) };
    match capturer.start() {
        Ok(_) => CErrorCode::Success,
        Err(_) => CErrorCode::CaptureError,
    }
}

/// 停止屏幕捕获
#[no_mangle]
pub extern "C" fn xdesk_capturer_stop(handle: *mut CaptureHandle) -> CErrorCode {
    if handle.is_null() {
        return CErrorCode::NullPointer;
    }

    let capturer = unsafe { &mut *(handle as *mut Box<dyn ScreenCapture>) };
    match capturer.stop() {
        Ok(_) => CErrorCode::Success,
        Err(_) => CErrorCode::CaptureError,
    }
}

/// 获取屏幕信息
#[no_mangle]
pub extern "C" fn xdesk_capturer_get_screen_info(
    handle: *mut CaptureHandle,
    out_info: *mut CScreenInfo,
) -> CErrorCode {
    if handle.is_null() || out_info.is_null() {
        return CErrorCode::NullPointer;
    }

    let capturer = unsafe { &*(handle as *mut Box<dyn ScreenCapture>) };
    match capturer.get_screen_info() {
        Ok(info) => {
            unsafe {
                (*out_info).width = info.width;
                (*out_info).height = info.height;
                (*out_info).scale_factor = info.scale_factor;
                (*out_info).refresh_rate = info.refresh_rate;
            }
            CErrorCode::Success
        }
        Err(_) => CErrorCode::CaptureError,
    }
}

/// 销毁屏幕捕获器
#[no_mangle]
pub extern "C" fn xdesk_destroy_capturer(handle: *mut CaptureHandle) {
    if !handle.is_null() {
        unsafe {
            let _ = Box::from_raw(handle as *mut Box<dyn ScreenCapture>);
        }
    }
}

// ===== 输入注入 FFI =====

/// 创建输入注入器
#[no_mangle]
pub extern "C" fn xdesk_create_injector() -> *mut InjectorHandle {
    match crate::input::create_injector() {
        Ok(injector) => Box::into_raw(Box::new(injector)) as *mut InjectorHandle,
        Err(e) => {
            eprintln!("Failed to create injector: {}", e);
            ptr::null_mut()
        }
    }
}

/// 注入鼠标移动事件
#[no_mangle]
pub extern "C" fn xdesk_inject_mouse_move(
    handle: *mut InjectorHandle,
    x: c_float,
    y: c_float,
) -> CErrorCode {
    if handle.is_null() {
        return CErrorCode::NullPointer;
    }

    let injector = unsafe { &mut *(handle as *mut Box<dyn InputInjector>) };
    let event = MouseEvent {
        x,
        y,
        button: None,
        event_type: MouseEventType::Move,
    };

    match injector.inject_mouse(&event) {
        Ok(_) => CErrorCode::Success,
        Err(_) => CErrorCode::InputError,
    }
}

/// 注入鼠标按下事件
#[no_mangle]
pub extern "C" fn xdesk_inject_mouse_down(
    handle: *mut InjectorHandle,
    x: c_float,
    y: c_float,
    button: u32, // 0=Left, 1=Middle, 2=Right (browser standard)
) -> CErrorCode {
    if handle.is_null() {
        return CErrorCode::NullPointer;
    }

    let injector = unsafe { &mut *(handle as *mut Box<dyn InputInjector>) };
    let mouse_button = match button {
        0 => crate::MouseButton::Left,
        1 => crate::MouseButton::Middle,
        2 => crate::MouseButton::Right,
        _ => return CErrorCode::InputError,
    };

    let event = MouseEvent {
        x,
        y,
        button: Some(mouse_button),
        event_type: MouseEventType::Down,
    };

    match injector.inject_mouse(&event) {
        Ok(_) => CErrorCode::Success,
        Err(_) => CErrorCode::InputError,
    }
}

/// 注入鼠标释放事件
#[no_mangle]
pub extern "C" fn xdesk_inject_mouse_up(
    handle: *mut InjectorHandle,
    x: c_float,
    y: c_float,
    button: u32, // 0=Left, 1=Middle, 2=Right (browser standard)
) -> CErrorCode {
    if handle.is_null() {
        return CErrorCode::NullPointer;
    }

    let injector = unsafe { &mut *(handle as *mut Box<dyn InputInjector>) };
    let mouse_button = match button {
        0 => crate::MouseButton::Left,
        1 => crate::MouseButton::Middle,
        2 => crate::MouseButton::Right,
        _ => return CErrorCode::InputError,
    };

    let event = MouseEvent {
        x,
        y,
        button: Some(mouse_button),
        event_type: MouseEventType::Up,
    };

    match injector.inject_mouse(&event) {
        Ok(_) => CErrorCode::Success,
        Err(_) => CErrorCode::InputError,
    }
}

/// 注入键盘按下事件
#[no_mangle]
pub extern "C" fn xdesk_inject_key_down(
    handle: *mut InjectorHandle,
    key_code: u32,
) -> CErrorCode {
    if handle.is_null() {
        return CErrorCode::NullPointer;
    }

    let injector = unsafe { &mut *(handle as *mut Box<dyn InputInjector>) };
    let event = KeyEvent {
        key_code,
        event_type: KeyEventType::Down,
    };

    match injector.inject_key(&event) {
        Ok(_) => CErrorCode::Success,
        Err(_) => CErrorCode::InputError,
    }
}

/// 注入键盘释放事件
#[no_mangle]
pub extern "C" fn xdesk_inject_key_up(
    handle: *mut InjectorHandle,
    key_code: u32,
) -> CErrorCode {
    if handle.is_null() {
        return CErrorCode::NullPointer;
    }

    let injector = unsafe { &mut *(handle as *mut Box<dyn InputInjector>) };
    let event = KeyEvent {
        key_code,
        event_type: KeyEventType::Up,
    };

    match injector.inject_key(&event) {
        Ok(_) => CErrorCode::Success,
        Err(_) => CErrorCode::InputError,
    }
}

/// 销毁输入注入器
#[no_mangle]
pub extern "C" fn xdesk_destroy_injector(handle: *mut InjectorHandle) {
    if !handle.is_null() {
        unsafe {
            let _ = Box::from_raw(handle as *mut Box<dyn InputInjector>);
        }
    }
}

// ===== 版本信息 =====

/// 获取库版本字符串
#[no_mangle]
pub extern "C" fn xdesk_version() -> *const c_char {
    concat!(env!("CARGO_PKG_VERSION"), "\0").as_ptr() as *const c_char
}

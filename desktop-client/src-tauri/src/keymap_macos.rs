// JavaScript KeyboardEvent.code 到 macOS CGKeyCode 的映射表
// 参考: https://eastmanreference.com/complete-list-of-applescript-key-codes

/// 将 JavaScript KeyboardEvent.code 转换为 macOS CGKeyCode
pub fn js_code_to_keycode(code: &str) -> Option<u32> {
    match code {
        // 字母键 A-Z
        "KeyA" => Some(0x00),
        "KeyB" => Some(0x0B),
        "KeyC" => Some(0x08),
        "KeyD" => Some(0x02),
        "KeyE" => Some(0x0E),
        "KeyF" => Some(0x03),
        "KeyG" => Some(0x05),
        "KeyH" => Some(0x04),
        "KeyI" => Some(0x22),
        "KeyJ" => Some(0x26),
        "KeyK" => Some(0x28),
        "KeyL" => Some(0x25),
        "KeyM" => Some(0x2E),
        "KeyN" => Some(0x2D),
        "KeyO" => Some(0x1F),
        "KeyP" => Some(0x23),
        "KeyQ" => Some(0x0C),
        "KeyR" => Some(0x0F),
        "KeyS" => Some(0x01),
        "KeyT" => Some(0x11),
        "KeyU" => Some(0x20),
        "KeyV" => Some(0x09),
        "KeyW" => Some(0x0D),
        "KeyX" => Some(0x07),
        "KeyY" => Some(0x10),
        "KeyZ" => Some(0x06),

        // 数字键 0-9 (主键盘区)
        "Digit0" => Some(0x1D),
        "Digit1" => Some(0x12),
        "Digit2" => Some(0x13),
        "Digit3" => Some(0x14),
        "Digit4" => Some(0x15),
        "Digit5" => Some(0x17),
        "Digit6" => Some(0x16),
        "Digit7" => Some(0x1A),
        "Digit8" => Some(0x1C),
        "Digit9" => Some(0x19),

        // 功能键 F1-F12
        "F1" => Some(0x7A),
        "F2" => Some(0x78),
        "F3" => Some(0x63),
        "F4" => Some(0x76),
        "F5" => Some(0x60),
        "F6" => Some(0x61),
        "F7" => Some(0x62),
        "F8" => Some(0x64),
        "F9" => Some(0x65),
        "F10" => Some(0x6D),
        "F11" => Some(0x67),
        "F12" => Some(0x6F),

        // 修饰键
        "ShiftLeft" => Some(0x38),     // kVK_Shift
        "ShiftRight" => Some(0x3C),    // kVK_RightShift
        "ControlLeft" => Some(0x3B),   // kVK_Control
        "ControlRight" => Some(0x3E),  // kVK_RightControl
        "AltLeft" => Some(0x3A),       // kVK_Option
        "AltRight" => Some(0x3D),      // kVK_RightOption
        "MetaLeft" => Some(0x37),      // kVK_Command
        "MetaRight" => Some(0x36),     // kVK_RightCommand

        // 特殊键
        "Enter" => Some(0x24),         // kVK_Return
        "Space" => Some(0x31),         // kVK_Space
        "Backspace" => Some(0x33),     // kVK_Delete
        "Tab" => Some(0x30),           // kVK_Tab
        "Escape" => Some(0x35),        // kVK_Escape
        "CapsLock" => Some(0x39),      // kVK_CapsLock

        // 导航键
        "ArrowLeft" => Some(0x7B),     // kVK_LeftArrow
        "ArrowUp" => Some(0x7E),       // kVK_UpArrow
        "ArrowRight" => Some(0x7C),    // kVK_RightArrow
        "ArrowDown" => Some(0x7D),     // kVK_DownArrow
        "Home" => Some(0x73),          // kVK_Home
        "End" => Some(0x77),           // kVK_End
        "PageUp" => Some(0x74),        // kVK_PageUp
        "PageDown" => Some(0x79),      // kVK_PageDown
        "Delete" => Some(0x75),        // kVK_ForwardDelete

        // 标点符号和特殊字符
        "Minus" => Some(0x1B),         // -
        "Equal" => Some(0x18),         // =
        "BracketLeft" => Some(0x21),   // [
        "BracketRight" => Some(0x1E),  // ]
        "Backslash" => Some(0x2A),     // \
        "Semicolon" => Some(0x29),     // ;
        "Quote" => Some(0x27),         // '
        "Comma" => Some(0x2B),         // ,
        "Period" => Some(0x2F),        // .
        "Slash" => Some(0x2C),         // /
        "Backquote" => Some(0x32),     // `

        // 小键盘数字键
        "Numpad0" => Some(0x52),
        "Numpad1" => Some(0x53),
        "Numpad2" => Some(0x54),
        "Numpad3" => Some(0x55),
        "Numpad4" => Some(0x56),
        "Numpad5" => Some(0x57),
        "Numpad6" => Some(0x58),
        "Numpad7" => Some(0x59),
        "Numpad8" => Some(0x5B),
        "Numpad9" => Some(0x5C),

        // 小键盘操作键
        "NumpadMultiply" => Some(0x43), // *
        "NumpadAdd" => Some(0x45),      // +
        "NumpadSubtract" => Some(0x4E), // -
        "NumpadDecimal" => Some(0x41),  // .
        "NumpadDivide" => Some(0x4B),   // /
        "NumpadEnter" => Some(0x4C),    // Enter
        "NumpadClear" => Some(0x47),    // Clear
        "NumpadEquals" => Some(0x51),   // =

        // 其他功能键
        "F13" => Some(0x69),
        "F14" => Some(0x6B),
        "F15" => Some(0x71),
        "F16" => Some(0x6A),
        "F17" => Some(0x40),
        "F18" => Some(0x4F),
        "F19" => Some(0x50),
        "F20" => Some(0x5A),

        // 多媒体键（macOS 特有，可能需要特殊权限）
        "AudioVolumeMute" => Some(0x4A),
        "AudioVolumeDown" => Some(0x49),
        "AudioVolumeUp" => Some(0x48),

        // 未知键
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_letter_keys() {
        assert_eq!(js_code_to_keycode("KeyA"), Some(0x00));
        assert_eq!(js_code_to_keycode("KeyZ"), Some(0x06));
    }

    #[test]
    fn test_digit_keys() {
        assert_eq!(js_code_to_keycode("Digit0"), Some(0x1D));
        assert_eq!(js_code_to_keycode("Digit9"), Some(0x19));
    }

    #[test]
    fn test_function_keys() {
        assert_eq!(js_code_to_keycode("F1"), Some(0x7A));
        assert_eq!(js_code_to_keycode("F12"), Some(0x6F));
    }

    #[test]
    fn test_modifier_keys() {
        assert_eq!(js_code_to_keycode("ShiftLeft"), Some(0x38));
        assert_eq!(js_code_to_keycode("ControlLeft"), Some(0x3B));
        assert_eq!(js_code_to_keycode("MetaLeft"), Some(0x37));
    }

    #[test]
    fn test_special_keys() {
        assert_eq!(js_code_to_keycode("Enter"), Some(0x24));
        assert_eq!(js_code_to_keycode("Space"), Some(0x31));
        assert_eq!(js_code_to_keycode("Escape"), Some(0x35));
    }

    #[test]
    fn test_unknown_key() {
        assert_eq!(js_code_to_keycode("UnknownKey"), None);
    }
}

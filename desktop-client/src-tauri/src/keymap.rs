// JavaScript KeyboardEvent.code 到 Windows Virtual-Key Code 的映射表
// 参考: https://docs.microsoft.com/en-us/windows/win32/inputdev/virtual-key-codes

/// 将 JavaScript KeyboardEvent.code 转换为 Windows VK code
pub fn js_code_to_vk(code: &str) -> Option<u32> {
    match code {
        // 字母键 A-Z (0x41-0x5A)
        "KeyA" => Some(0x41),
        "KeyB" => Some(0x42),
        "KeyC" => Some(0x43),
        "KeyD" => Some(0x44),
        "KeyE" => Some(0x45),
        "KeyF" => Some(0x46),
        "KeyG" => Some(0x47),
        "KeyH" => Some(0x48),
        "KeyI" => Some(0x49),
        "KeyJ" => Some(0x4A),
        "KeyK" => Some(0x4B),
        "KeyL" => Some(0x4C),
        "KeyM" => Some(0x4D),
        "KeyN" => Some(0x4E),
        "KeyO" => Some(0x4F),
        "KeyP" => Some(0x50),
        "KeyQ" => Some(0x51),
        "KeyR" => Some(0x52),
        "KeyS" => Some(0x53),
        "KeyT" => Some(0x54),
        "KeyU" => Some(0x55),
        "KeyV" => Some(0x56),
        "KeyW" => Some(0x57),
        "KeyX" => Some(0x58),
        "KeyY" => Some(0x59),
        "KeyZ" => Some(0x5A),

        // 数字键 0-9 (主键盘区)
        "Digit0" => Some(0x30),
        "Digit1" => Some(0x31),
        "Digit2" => Some(0x32),
        "Digit3" => Some(0x33),
        "Digit4" => Some(0x34),
        "Digit5" => Some(0x35),
        "Digit6" => Some(0x36),
        "Digit7" => Some(0x37),
        "Digit8" => Some(0x38),
        "Digit9" => Some(0x39),

        // 功能键 F1-F12
        "F1" => Some(0x70),
        "F2" => Some(0x71),
        "F3" => Some(0x72),
        "F4" => Some(0x73),
        "F5" => Some(0x74),
        "F6" => Some(0x75),
        "F7" => Some(0x76),
        "F8" => Some(0x77),
        "F9" => Some(0x78),
        "F10" => Some(0x79),
        "F11" => Some(0x7A),
        "F12" => Some(0x7B),

        // 修饰键
        "ShiftLeft" | "ShiftRight" => Some(0x10),   // VK_SHIFT
        "ControlLeft" | "ControlRight" => Some(0x11), // VK_CONTROL
        "AltLeft" | "AltRight" => Some(0x12),       // VK_MENU (Alt)
        "MetaLeft" | "MetaRight" => Some(0x5B),     // VK_LWIN / VK_RWIN

        // 特殊键
        "Enter" => Some(0x0D),         // VK_RETURN
        "Space" => Some(0x20),         // VK_SPACE
        "Backspace" => Some(0x08),     // VK_BACK
        "Tab" => Some(0x09),           // VK_TAB
        "Escape" => Some(0x1B),        // VK_ESCAPE
        "CapsLock" => Some(0x14),      // VK_CAPITAL

        // 导航键
        "ArrowLeft" => Some(0x25),     // VK_LEFT
        "ArrowUp" => Some(0x26),       // VK_UP
        "ArrowRight" => Some(0x27),    // VK_RIGHT
        "ArrowDown" => Some(0x28),     // VK_DOWN
        "Home" => Some(0x24),          // VK_HOME
        "End" => Some(0x23),           // VK_END
        "PageUp" => Some(0x21),        // VK_PRIOR
        "PageDown" => Some(0x22),      // VK_NEXT
        "Insert" => Some(0x2D),        // VK_INSERT
        "Delete" => Some(0x2E),        // VK_DELETE

        // 标点符号和特殊字符
        "Minus" => Some(0xBD),         // VK_OEM_MINUS (-)
        "Equal" => Some(0xBB),         // VK_OEM_PLUS (=)
        "BracketLeft" => Some(0xDB),   // VK_OEM_4 ([)
        "BracketRight" => Some(0xDD),  // VK_OEM_6 (])
        "Backslash" => Some(0xDC),     // VK_OEM_5 (\)
        "Semicolon" => Some(0xBA),     // VK_OEM_1 (;)
        "Quote" => Some(0xDE),         // VK_OEM_7 (')
        "Comma" => Some(0xBC),         // VK_OEM_COMMA (,)
        "Period" => Some(0xBE),        // VK_OEM_PERIOD (.)
        "Slash" => Some(0xBF),         // VK_OEM_2 (/)
        "Backquote" => Some(0xC0),     // VK_OEM_3 (`)

        // 小键盘数字键
        "Numpad0" => Some(0x60),
        "Numpad1" => Some(0x61),
        "Numpad2" => Some(0x62),
        "Numpad3" => Some(0x63),
        "Numpad4" => Some(0x64),
        "Numpad5" => Some(0x65),
        "Numpad6" => Some(0x66),
        "Numpad7" => Some(0x67),
        "Numpad8" => Some(0x68),
        "Numpad9" => Some(0x69),

        // 小键盘操作键
        "NumpadMultiply" => Some(0x6A), // VK_MULTIPLY (*)
        "NumpadAdd" => Some(0x6B),      // VK_ADD (+)
        "NumpadSubtract" => Some(0x6D), // VK_SUBTRACT (-)
        "NumpadDecimal" => Some(0x6E),  // VK_DECIMAL (.)
        "NumpadDivide" => Some(0x6F),   // VK_DIVIDE (/)
        "NumpadEnter" => Some(0x0D),    // VK_RETURN
        "NumLock" => Some(0x90),        // VK_NUMLOCK

        // 其他功能键
        "ScrollLock" => Some(0x91),     // VK_SCROLL
        "Pause" => Some(0x13),          // VK_PAUSE
        "PrintScreen" => Some(0x2C),    // VK_SNAPSHOT

        // 多媒体键
        "AudioVolumeMute" => Some(0xAD),    // VK_VOLUME_MUTE
        "AudioVolumeDown" => Some(0xAE),    // VK_VOLUME_DOWN
        "AudioVolumeUp" => Some(0xAF),      // VK_VOLUME_UP
        "MediaTrackNext" => Some(0xB0),     // VK_MEDIA_NEXT_TRACK
        "MediaTrackPrevious" => Some(0xB1), // VK_MEDIA_PREV_TRACK
        "MediaStop" => Some(0xB2),          // VK_MEDIA_STOP
        "MediaPlayPause" => Some(0xB3),     // VK_MEDIA_PLAY_PAUSE

        // 未知键
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_letter_keys() {
        assert_eq!(js_code_to_vk("KeyA"), Some(0x41));
        assert_eq!(js_code_to_vk("KeyZ"), Some(0x5A));
    }

    #[test]
    fn test_digit_keys() {
        assert_eq!(js_code_to_vk("Digit0"), Some(0x30));
        assert_eq!(js_code_to_vk("Digit9"), Some(0x39));
    }

    #[test]
    fn test_function_keys() {
        assert_eq!(js_code_to_vk("F1"), Some(0x70));
        assert_eq!(js_code_to_vk("F12"), Some(0x7B));
    }

    #[test]
    fn test_modifier_keys() {
        assert_eq!(js_code_to_vk("ShiftLeft"), Some(0x10));
        assert_eq!(js_code_to_vk("ControlLeft"), Some(0x11));
        assert_eq!(js_code_to_vk("AltLeft"), Some(0x12));
    }

    #[test]
    fn test_special_keys() {
        assert_eq!(js_code_to_vk("Enter"), Some(0x0D));
        assert_eq!(js_code_to_vk("Space"), Some(0x20));
        assert_eq!(js_code_to_vk("Escape"), Some(0x1B));
    }

    #[test]
    fn test_unknown_key() {
        assert_eq!(js_code_to_vk("UnknownKey"), None);
    }
}

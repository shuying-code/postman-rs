//! Helpers for printing untrusted network/collection data to a terminal.（中文说明）
use std::borrow::Cow; // 引入模块 std::borrow::Cow

/// Escape terminal control characters while keeping ordinary line breaks.（中文说明）
///
/// Server-controlled strings (response bodies, headers, SSE/WebSocket/MQTT（中文说明：服务端、响应）
/// messages) must never be able to emit ANSI/OSC escape sequences directly.（中文说明）
pub fn terminal_safe(input: &str) -> Cow<'_, str> { // 定义公开函数 terminal_safe
    let needs_escape = input.chars().any(is_unsafe_terminal_char); // 绑定变量 needs_escape
    if !needs_escape { // 条件判断
        return Cow::Borrowed(input); // 返回结果
    } // 结束代码块

    let mut out = String::with_capacity(input.len() + 16); // 声明可变变量 out
    for ch in input.chars() { // 遍历循环
        if ch == '\n' { // 条件判断
            out.push(ch); // 执行语句
        } else if is_unsafe_terminal_char(ch) { // 否则若满足条件
            out.push_str(&format!("\\u{{{:x}}}", ch as u32)); // 执行语句
        } else { // 否则分支
            out.push(ch); // 执行语句
        } // 结束代码块
    } // 结束代码块
    Cow::Owned(out) // 执行语句
} // 结束代码块

fn is_unsafe_terminal_char(ch: char) -> bool { // 定义函数 is_unsafe_terminal_char
    ch.is_control() // 执行语句
        || matches!( // 执行语句
            ch, // 传入或列举 ch
            '\u{061c}' // 执行语句
                | '\u{200e}' // 执行语句
                | '\u{200f}' // 执行语句
                | '\u{202a}'..='\u{202e}' // 执行语句
                | '\u{2066}'..='\u{2069}' // 执行语句
        ) // 结束代码块
} // 结束代码块

#[cfg(test)] // 仅测试环境编译
mod tests { // 声明子模块 tests
    use super::terminal_safe; // 引入模块 super::terminal_safe

    #[test] // 单元测试用例标记
    fn keeps_text_and_newlines() { // 定义函数 keeps_text_and_newlines
        assert_eq!(terminal_safe("hello\nworld"), "hello\nworld"); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn escapes_ansi_and_carriage_returns() { // 定义函数 escapes_ansi_and_carriage_returns
        assert_eq!( // 断言校验结果
            terminal_safe("\x1b]52;c;ZGF0YQ==\x07\r\nnext"), // 调用 terminal_safe
            "\\u{1b}]52;c;ZGF0YQ==\\u{7}\\u{d}\nnext" // 执行语句
        ); // 执行语句
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn escapes_bidi_overrides() { // 定义函数 escapes_bidi_overrides
        assert_eq!(terminal_safe("a\u{202e}b"), "a\\u{202e}b"); // 断言校验结果
    } // 结束代码块
} // 结束代码块

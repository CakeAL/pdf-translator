use std::{thread, time::Duration};

use anyhow::{Result, anyhow};
use swift_rs::{SRString, swift};

swift!(fn translate(text: SRString) -> SRString);

// 需要先加载模型，尝试进行一次翻译来启动，尝试3次
pub fn start_translator() -> Result<()> {
    for _ in 0..3 {
        if execute_translate("233") == "Translation failed" {
            thread::sleep(Duration::from_millis(500));
            continue;
        } else {
            return Ok(());
        }
    }
    Err(anyhow!("加载翻译模型失败!!!"))
}

pub fn execute_translate(text: &str) -> String {
    unsafe { translate(text.into()).to_string() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_translate() {
        start_translator().unwrap();
        let text = "Hello, World!";
        let translated = execute_translate(text);
        dbg!(translated.to_string());
    }
}

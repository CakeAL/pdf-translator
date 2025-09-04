use swift_rs::{swift, SRString};

swift!(fn translate(text: SRString) -> SRString);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_translate() {
        let text = "Hello, world!".into();
        let translated = unsafe { translate(text) };
        dbg!(translated.to_string());
    }
}
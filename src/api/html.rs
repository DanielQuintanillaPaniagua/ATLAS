/// Escapa texto del usuario antes de meterlo en HTML, para evitar XSS.
pub fn escape(text: &str) -> String {
    text.replace('&', "&amp;") // debe ir primero
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

#[cfg(test)]
mod tests {
    use super::escape;

    #[test]
    fn escapes_html_characters() {
        assert_eq!(escape("<a href='x'>&"), "&lt;a href=&#39;x&#39;&gt;&amp;");
    }
}

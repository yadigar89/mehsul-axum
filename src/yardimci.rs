pub fn html_temizle(metn: &str) -> String {
    metn.replace("&", "&amp;")
        .replace("<", "&lt;")
        .replace(">", "&gt;")
}
#[cfg(test)]
mod testler {
    use super::*;
    #[test]
    fn kicik_isare_temizlenir() {
        assert_eq!(html_temizle("<b>"), "&lt;b&gt;");
    }
}
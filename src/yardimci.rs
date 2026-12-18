pub fn html_temizle(metn: &str) -> String {
    metn.replace("&", "&amp;")
        .replace("<", "&lt;")
        .replace(">", "&gt;")
}

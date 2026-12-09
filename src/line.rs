#[derive(Debug)]
pub struct Line {
    pub line_num: String,
    pub dir: String,
    pub bg_color: String,
    pub fg_color: String,
}
impl Line {
    pub fn badge(&self) -> String {
        let label = format!(" {:<3} ", self.line_num);
        match (Self::rgb(&self.fg_color), Self::rgb(&self.bg_color)) {
            (Some((fr, fg, fb)), Some((br, bg, bb))) => {
                format!("\x1b[38;2;{fr};{fg};{fb}m\x1b[48;2;{br};{bg};{bb}m{label}\x1b[0m")
            }
            _ => label,
        }
    }
    fn rgb(hex: &str) -> Option<(u8, u8, u8)> {
        let h = hex.trim_start_matches('#');
        if h.len() != 6 { return None; }
        Some((
            u8::from_str_radix(&h[0..2], 16).ok()?,
            u8::from_str_radix(&h[2..4], 16).ok()?,
            u8::from_str_radix(&h[4..6], 16).ok()?,
        ))
    }

    pub fn from_service_journey(sj: &serde_json::Value) -> Option<Self> {
        let line = &sj["line"];
        Some(Line {
            line_num: line["name"].as_str()?.split_whitespace().last()?.to_owned(),
            dir: sj["direction"].as_str()?.to_owned(),
            bg_color: line["backgroundColor"].as_str().unwrap_or("#000000").to_owned(),
            fg_color: line["foregroundColor"].as_str().unwrap_or("#ffffff").to_owned(),
        })
    }
}

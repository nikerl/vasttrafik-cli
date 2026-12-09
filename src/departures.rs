use std::fmt;
use crate::{
    line::Line,
    get,
    BASE_URL,
    DIM, BOLD, RESET
};


#[derive(Debug)]
pub struct Departure {
    pub line: Line, // Line number
    pub time: String,
    pub platform: String,
}
impl Departure {
    pub fn from_json(d: &serde_json::Value) -> Option<Self> {
        let sj = &d["serviceJourney"];
        let line = &sj["line"];
        Some(Departure {
            line: Line {
                line_num: line["name"].as_str()?.split_whitespace().last()?.to_owned(),
                dir: sj["direction"].as_str()?.to_owned(),
                bg_color: line["backgroundColor"].as_str().unwrap_or("#000000").to_owned(),
                fg_color: line["foregroundColor"].as_str().unwrap_or("#ffffff").to_owned(),
            },
            time: d["estimatedTime"].as_str().or(d["plannedTime"].as_str())?.get(11..16)?.to_owned(),   // "22:14"
            platform: d["stopPoint"]["platform"].as_str().unwrap_or("-").to_owned(),
        })
    }
}
impl fmt::Display for Departure {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let w = f.width().unwrap_or(0);
        let plat = if self.platform == "-" {
            String::new()
        } else {
            format!("{DIM}plat {}{RESET}", self.platform)
        };
        write!(
            f,
            "{BOLD}{}{RESET}  {}  {:<w$}  {}",
            self.time,
            self.line.badge(),
            self.line.dir,
            plat,
        )
    }
}


pub fn departures(token: &str, stop_gid: &str, limit: u32) -> Result<Vec<Departure>, Box<dyn std::error::Error>> {
    let dep = get(token, &format!("{BASE_URL}/stop-areas/{stop_gid}/departures"), &[("limit", &format!("{}", limit))])?;
    let mut departures: Vec<Departure> = vec![];
    for d in dep["results"].as_array().ok_or("no results")? {
        match Departure::from_json(d) {
            Some(x) => departures.push(x),
            None => eprintln!("rejected: line={:?} dir={:?} est={:?} planned={:?}",
                d["serviceJourney"]["line"]["name"],
                d["serviceJourney"]["direction"],
                d["estimatedTime"],
                d["plannedTime"]),
        }
    }
    return Ok(departures);
}

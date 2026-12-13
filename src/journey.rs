use std::fmt;

use crate::{
    BASE_URL, get, line::Line,
    DIM, RESET, BOLD, RED
};

#[derive(Debug)]
pub struct Walk {
    pub minutes: u64,
    pub meters: u64,
}

impl Walk {
    pub fn from_json(l: &serde_json::Value) -> Option<Self> {
        if l["transportMode"].as_str()? != "walk" {
            return None;
        }
        Some(Walk {
            minutes: l["estimatedDurationInMinutes"]
                .as_u64()
                .or(l["plannedDurationInMinutes"].as_u64())?,
            meters: l["distanceInMeters"].as_u64().unwrap_or(0),
        })
    }
}

#[derive(Debug)]
pub struct Leg {
    pub line: Line,
    pub from: String,
    pub to: String,
    pub dep: String, // "22:14"
    pub arr: String,
    pub platform: String,
    pub cancelled: bool,
    pub index: i64, // journeyLegIndex
    pub walk_after: Option<Walk>,
}

impl Leg {
    pub fn from_json(l: &serde_json::Value) -> Option<Self> {
        let hhmm = |est: &serde_json::Value, planned: &serde_json::Value| -> Option<String> {
            Some(est.as_str().or(planned.as_str())?.get(11..16)?.to_owned())
        };
        Some(Leg {
            line: Line::from_service_journey(&l["serviceJourney"])?,
            from: l["origin"]["stopPoint"]["name"].as_str()?.to_owned(),
            to: l["destination"]["stopPoint"]["name"].as_str()?.to_owned(),
            dep: hhmm(&l["estimatedDepartureTime"], &l["plannedDepartureTime"])?,
            arr: hhmm(&l["estimatedArrivalTime"], &l["plannedArrivalTime"])?,
            platform: l["origin"]["stopPoint"]["platform"].as_str().unwrap_or("-").to_owned(),
            cancelled: l["isCancelled"].as_bool().unwrap_or(false),
            index: l["journeyLegIndex"].as_i64()?,
            walk_after: None,
        })
    }
}

impl fmt::Display for Leg {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // departure line
        write!(f, "{}  {}", self.dep, self.from)?;
        if self.platform != "-" {
            write!(f, "  {DIM}plat {}{RESET}", self.platform)?;
        }
        writeln!(f)?;

        // ride line
        write!(f, "{:5}  {DIM}│{RESET} {}  {DIM}mot{RESET} {}", "", self.line.badge(), self.line.dir)?;
        if self.cancelled {
            write!(f, "  {RED}INSTÄLLD{RESET}")?;
        }
        writeln!(f)?;

        // arrival line
        write!(f, "{}  {}", self.arr, self.to)
    }
}

pub struct Journey {
    legs: Vec<Leg>
}
impl Journey {
    pub fn new() -> Self {
        Journey { legs: vec![] }
    }
}
impl fmt::Display for Journey {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let (Some(first), Some(last)) = (self.legs.first(), self.legs.last()) else {
            return Ok(());
        };
        let changes = self.legs.len() - 1;
        writeln!(
            f,
            "{BOLD}{} → {}{RESET}  {DIM}{} byte{}{RESET}",
            first.dep,
            last.arr,
            changes,
            if changes == 1 { "" } else { "s" },
        )?;
        for (i, l) in self.legs.iter().enumerate() {
            if i > 0 {
                match &self.legs[i - 1].walk_after {
                    Some(w) => {
                        write!(f, "{:5}  {DIM}│ gå {} min, {} m", "", w.minutes, w.meters)?;
                        writeln!(f, "{RESET}")?;
                    }
                    None => writeln!(f)?,
                }
            }
            writeln!(f, "{l}")?;
        }
        Ok(())
    }
}


pub fn search_journey(token: &str, orig_gid: &str, dest_gid: &str, time: &str, limit: u32) -> Result<Vec<Journey>, Box<dyn std::error::Error>> {
    let v = get(token, &format!("{BASE_URL}/journeys?originGid={orig_gid}&destinationGid={dest_gid}&limit={limit}&dateTime={time}"), &[("", "")])?;
    let results = v["results"].as_array().ok_or("no results")?;
    let mut journeys: Vec<Journey> = vec![];
    for r in results {
        let mut j: Journey = Journey::new();
        for leg in r["tripLegs"].as_array().into_iter().flatten() {
            if let Some(l) = Leg::from_json(leg) {
                j.legs.push(l);
            }
        }
        // attach walking links to the leg they follow
        for link in r["connectionLinks"].as_array().into_iter().flatten() {
            let Some(idx) = link["journeyLegIndex"].as_i64() else { continue };
            if let Some(leg) = j.legs.iter_mut().find(|l| l.index == idx - 1) {
                leg.walk_after = Walk::from_json(link);
            }
        }
        journeys.push(j);
    }
    journeys.truncate(limit as usize);
    return Ok(journeys);
}

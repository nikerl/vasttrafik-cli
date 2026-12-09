use std::fmt;

use crate::{
    BASE_URL, get, journey, line::Line,
    DIM, RESET, BOLD, RED
};



#[derive(Debug)]
pub struct Leg {
    pub line: Line,
    pub from: String,
    pub to: String,
    pub dep: String, // "22:14"
    pub arr: String,
    pub platform: String,
    pub cancelled: bool,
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
            write!(f, "  {RED}CANCELLED{RESET}")?;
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
            "{BOLD}{} → {}{RESET}  {DIM}{} change{}{RESET}",
            first.dep,
            last.arr,
            changes,
            if changes == 1 { "" } else { "s" },
        )?;
        for (i, l) in self.legs.iter().enumerate() {
            if i > 0 {
                writeln!(f)?;
            }
            writeln!(f, "{l}")?;
        }
        Ok(())
    }
}


//journeys?originGid=10000&destinationGid=20000&limit=10&onlyDirectConnections=false&includeNearbyStopAreas=false&useRealTimeMode=false&includeOccupancy=false&bodSearch=false
pub fn search_journey(token: &str, orig_gid: &str, dest_gid: &str, limit: u32) -> Result<Vec<Journey>, Box<dyn std::error::Error>> {
    let v = get(token, &format!("{BASE_URL}/journeys?originGid={orig_gid}&destinationGid={dest_gid}"), &[("limit", &format!("{}", limit))])?;
    let results = v["results"].as_array().ok_or("no results")?;
    let mut journeys: Vec<Journey> = vec![];
    for (i, r) in results.iter().enumerate() {
        let mut j: Journey = Journey::new();
        //println!("Option {}", i + 1);
        for leg in r["tripLegs"].as_array().into_iter().flatten() {
            if let Some(l) = Leg::from_json(leg) {
                //println!("  {l}");
                j.legs.push(l);
            }
        }
        journeys.push(j);
    }
    return Ok(journeys);
}
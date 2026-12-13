use clap::Parser;
use std::env;
use chrono::{Duration, NaiveTime, SecondsFormat, TimeZone, Timelike, Utc};
use chrono_tz::Europe::Stockholm;

mod auth;
mod departures;
mod journey;
mod line;
use crate::{
    auth::get_token,
    departures::departures,
    journey::{search_journey}
};

pub const BASE_URL: &'static str = "https://ext-api.vasttrafik.se/pr/v4";

const DIM: &str = "\x1b[2m";
const BOLD: &str = "\x1b[1m";
const RED: &str = "\x1b[31m";
const RESET: &str = "\x1b[0m";

#[derive(Parser, Debug)]
struct Args {
    /// Origin stop
    orig: String,

    /// Destination stop; if given, plans a journey instead of showing a departure board
    dest: Option<String>,

    /// Number of results
    #[arg(short, long)]
    gräns: Option<u32>,

    #[arg(short, long)]
    linje: Option<String>,

    #[arg(short, long)]
    plat: Option<String>,

    #[arg(short, long)]
    tid: Option<String>,
}

pub fn get(token: &str, url: &str, query: &[(&str, &str)]) -> Result<serde_json::Value, ureq::Error> {
    ureq::get(url)
        .header("Authorization", format!("Bearer {token}"))
        .query_pairs(query.iter().copied())
        .call()?
        .body_mut()
        .read_json()
}

// Fuzzy search stop name 
// Returns (real_stop_name, stop_gid)
pub fn stop_name_to_gid(stop_name: &str, token: &str) -> Result<(String, String), Box<dyn std::error::Error>> {
    let found = get(token, &format!("{BASE_URL}/locations/by-text"),
                    &[("q", stop_name), ("types", "stoparea"), ("limit", "1")])?;
    let stop = found["results"].get(0).ok_or("Hållplatsen hittades inte")?;
    let gid = stop["gid"].as_str().ok_or("no gid")?;
    let real_name = stop["name"].as_str().ok_or("Hållplatsen hittades inte")?;

    return Ok((real_name.to_owned(), gid.to_owned()));
}

fn hhmm_to_rfc3339(hhmm: Option<String>) -> Result<String, Box<dyn std::error::Error>> {
    let now_tz = Utc::now().with_timezone(&Stockholm);

    let Some(s) = hhmm else {
        return Ok(now_tz.to_rfc3339_opts(SecondsFormat::Secs, false));
    };

    let (h, m) = s.split_once(':').ok_or("expected HH:MM")?;
    let (h, m): (i64, i64) = (h.parse()?, m.parse()?);
    if !(0..48).contains(&h) || !(0..60).contains(&m) {
        return Err("time out of range".into());
    }

    let now = now_tz.naive_local();
    let today = now.date().and_time(NaiveTime::MIN);

    let mut dt = today + Duration::minutes(h * 60 + m);
    if dt < now.with_second(0).unwrap().with_nanosecond(0).unwrap() {
        dt += Duration::days(1);
    }

    let dt = Stockholm
        .from_local_datetime(&dt)
        .earliest()
        .ok_or("nonexistent local time")?;
    Ok(dt.to_rfc3339_opts(SecondsFormat::Secs, false))
}


fn board(token: &str, stop: &str, limit: Option<u32>, linje: Option<String>, plat: Option<String>) {
    let limit = limit.unwrap_or(10);

    let (stop_name, stop_gid) = stop_name_to_gid(stop, &token).expect("Error converting stopname to gid");

    let mut deps = departures(&token, &stop_gid, limit).expect("Error getting departures");
    if let Some(l) = &linje {
        deps.retain(|d| l.eq_ignore_ascii_case(&d.line.line_num));
    }
    if let Some(p) = &plat {
        deps.retain(|d| p.eq_ignore_ascii_case(&d.platform));
    }

    if deps.len() == 0 {
        println!("Inga avgångar från '{}' just nu", stop_name)
    }
    else {
        println!("Avgångar: {}", stop_name);
        let w = deps.iter().map(|d| d.line.dir.chars().count()).max().unwrap_or(0);
        println!("{DIM}{:5}  {:5}  {:<w$}  Platform{RESET}", "Tid", "Linje", "Mot");
        for d in &deps {
            println!("{d:w$}");
        }
    }
}

fn journey(token: &str, orig: &str, dest: &str, time: Option<String>, limit: Option<u32>) {
    let limit = limit.unwrap_or(5);

    let time = hhmm_to_rfc3339(time).unwrap().replace('+', "%2B");

    let (stop_name_orig, stop_gid_orig) = stop_name_to_gid(orig, &token).expect("Error converting stopname to gid");
    let (stop_name_dest, stop_gid_dest) = stop_name_to_gid(dest, &token).expect("Error converting stopname to gid");
    let journeys = search_journey(&token, &stop_gid_orig, &stop_gid_dest, &time, limit).expect("Error getting journies");
    
    println!("Resor från {} till {}", stop_name_orig, stop_name_dest);
    let mut idx = 1;
    for j in journeys {
        println!("Alternativ {}:", idx); idx += 1;
        println!("{}", j);
    }
}


fn main() {
    let exe_path = env::current_exe().expect("failed to get executable path");
    let exe_dir = exe_path.parent().expect("executable has no parent directory");
    let env_path = exe_dir.join(".env");
    
    dotenvy::from_path(&env_path)
        .unwrap_or_else(|e| panic!("failed to load {}: {e}", env_path.display()));

    let token = get_token().expect("Error getting token");

    let args = Args::parse();
    match &args.dest {
        None => board(&token, &args.orig, args.gräns, args.linje, args.plat),
        Some(dest) => journey(&token, &args.orig, dest, args.tid, args.gräns),
    }
}

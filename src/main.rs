use std::{env, process::exit};
use loadenv;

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

fn main() {
    let args: Vec<String> = env::args().collect();
    
    
    loadenv::load().ok();
    let token = get_token().unwrap();

    // Departures
    if args.len() == 2 {
        let (stop_name, stop_gid) = stop_name_to_gid(&args[1].clone(), &token).unwrap();
    
        let deps = departures(&token, &stop_gid, 25).unwrap();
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

    // Journeys
    if args.len() == 3 {
        let (stop_name_orig, stop_gid_orig) = stop_name_to_gid(&args[1].clone(), &token).unwrap();
        let (stop_name_dest, stop_gid_dest) = stop_name_to_gid(&args[2].clone(), &token).unwrap();
        let journeys = search_journey(&token, &stop_gid_orig, &stop_gid_dest, 5).unwrap();
        
        println!("Resor från {} till {}", stop_name_orig, stop_name_dest);
        let mut idx = 1;
        for j in journeys {
            println!("Alternativ {}:", idx); idx += 1;
            println!("{}", j);
        }
    }
}

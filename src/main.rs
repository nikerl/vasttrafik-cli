use std::{env, process::exit};
use loadenv;

mod auth;
mod departures;
mod line;
use crate::{
    auth::get_token,
    departures::{departures},
};

pub const BASE_URL: &'static str = "https://ext-api.vasttrafik.se/pr/v4";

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
    if args.len() != 2 {
        exit(1);
    }
    
    loadenv::load().ok();
    let token = get_token().unwrap();

    let (stop_name, stop_gid) = stop_name_to_gid(&args[1].clone(), &token).unwrap();

    let deps = departures(&token, &stop_gid, 25).unwrap();
    if deps.len() == 0 {
        println!("Inga avgångar från '{}' just nu", stop_name)
    }
    else {
        println!("Avgångar: {}", stop_name);
        for d in deps {
            println!("{}", d);
        }
    }
}

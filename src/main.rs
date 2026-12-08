use std::{env, process::exit};
use loadenv;

mod auth;
mod departures;
mod line;
use crate::{
    auth::get_token,
    departures::{departures},
};

pub fn get(token: &str, url: &str, query: &[(&str, &str)]) -> Result<serde_json::Value, ureq::Error> {
    ureq::get(url)
        .header("Authorization", format!("Bearer {token}"))
        .query_pairs(query.iter().copied())
        .call()?
        .body_mut()
        .read_json()
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        exit(1);
    }
    let stop = args[1].clone();

    loadenv::load().ok();
    let token = get_token().unwrap();
    let deps = departures(&token, &stop, 25).unwrap();

    if deps.len() == 0 {
        println!("Inga avgångar från '{}' just nu", stop)
    }
    else {
        println!("Avgångar: {}", stop);
        for d in deps {
            println!("{}", d);
        }
    }
}

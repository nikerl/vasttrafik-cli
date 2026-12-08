use std::{
    fs,
    os::unix::fs::OpenOptionsExt, 
    io::Write, 
    path::PathBuf, 
    time::{SystemTime, UNIX_EPOCH}
};

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs()
}

fn cache_path() -> PathBuf {
    let mut p = dirs::cache_dir().expect("no cache dir");
    p.push("vasttrafik_cli");
    fs::create_dir_all(&p).ok();
    p.push("token.json");
    p
}

fn load_cached() -> Option<String> {
    let v: serde_json::Value = serde_json::from_slice(&fs::read(cache_path()).ok()?).ok()?;
    let exp = v["expires_at"].as_u64()?;
    (exp > now() + 60).then(|| v["access_token"].as_str().map(str::to_owned))?
}

fn save(token: &str, expires_in: u64) -> std::io::Result<()> {
    let body = serde_json::json!({ "access_token": token, "expires_at": now() + expires_in });
    let mut f = fs::OpenOptions::new()
        .write(true).create(true).truncate(true)
        .mode(0o600) // token is a credential
        .open(cache_path())?;
    f.write_all(body.to_string().as_bytes())
}

pub fn get_token() -> Result<String, Box<dyn std::error::Error>> {
    if let Some(t) = load_cached() {
        return Ok(t);
    }
    let auth_key = std::env::var("AUTH_KEY")?;
    let v: serde_json::Value = ureq::post("https://ext-api.vasttrafik.se/token")
        .header("Authorization", format!("Basic {auth_key}"))
        .send_form([("grant_type", "client_credentials")])?
        .body_mut()
        .read_json()?;

    let token = v["access_token"].as_str().ok_or("no access_token")?.to_owned();
    save(&token, v["expires_in"].as_u64().unwrap_or(3600))?;
    Ok(token)
}

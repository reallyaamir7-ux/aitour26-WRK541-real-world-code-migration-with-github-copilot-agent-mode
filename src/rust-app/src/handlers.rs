use actix_files::NamedFile;
use actix_web::{get, web, HttpResponse, Responder};
use once_cell::sync::Lazy;
use serde_json::Value;
use serde::Serialize;
use std::path::PathBuf;

static DATA: Lazy<Value> = Lazy::new(|| {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../python-app/webapp/weather.json");
    let s = std::fs::read_to_string(path).expect("failed to read weather.json");
    serde_json::from_str(&s).expect("weather.json is invalid JSON")
});

#[derive(Serialize)]
struct Health {
    status: &'static str,
}

#[get("/health")]
pub async fn health() -> impl Responder {
    HttpResponse::Ok().json(Health { status: "ok" })
}

#[get("/hello")]
pub async fn hello() -> impl Responder {
    HttpResponse::Ok().body("Hello from Rust (Actix-web)!")
}

pub async fn weather() -> actix_web::Result<NamedFile> {
    // Serve the file directly
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../python-app/webapp/weather.json");
    Ok(NamedFile::open(path)?)
}

pub async fn countries() -> impl Responder {
    match DATA.as_object() {
        Some(map) => {
            let keys: Vec<String> = map.keys().cloned().collect();
            HttpResponse::Ok().json(keys)
        }
        None => HttpResponse::InternalServerError().body("Invalid data format"),
    }
}

pub async fn monthly_average(path: web::Path<(String, String, String)>) -> impl Responder {
    let (country, city, month) = path.into_inner();
    // Navigate the JSON structure safely
    if let Some(country_v) = DATA.get(&country) {
        if let Some(city_v) = country_v.get(&city) {
            if let Some(month_v) = city_v.get(&month) {
                return HttpResponse::Ok().json(month_v);
            }
        }
    }
    HttpResponse::NotFound().body("Not found")
}

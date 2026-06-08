use actix_web::{web, App, HttpServer, HttpResponse, get, post};
use serde::{Deserialize, Serialize};
use sled::Db;
use std::sync::Mutex;
use chrono::Utc;

const SHORT_LEN: usize = 7;

#[derive(Serialize, Deserialize, Clone)]
struct Link {
    url: String,
    created: String,
    clicks: u64,
}

#[derive(Deserialize)]
struct ShortenRequest {
    url: String,
    #[serde(default)]
    custom: Option<String>,
}

#[derive(Serialize)]
struct ShortenResponse {
    short: String,
    original: String,
}

struct AppState {
    db: Mutex<Db>,
}

/// POST /shorten — create a short link
#[post("/shorten")]
async fn shorten(
    data: web::Data<AppState>,
    body: web::Json<ShortenRequest>,
) -> HttpResponse {
    let url = body.url.trim().to_string();
    if url.is_empty() || !url.starts_with("http") {
        return HttpResponse::BadRequest().json(serde_json::json!({
            "error": "Invalid URL"
        }));
    }

    let db = data.db.lock().unwrap();

    let short = if let Some(ref custom) = body.custom {
        if !custom.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '_') {
            return HttpResponse::BadRequest().json(serde_json::json!({
                "error": "Custom code: alphanumeric, dash, underscore only"
            }));
        }
        if db.contains_key(custom).unwrap_or(false) {
            return HttpResponse::Conflict().json(serde_json::json!({
                "error": "Custom code already taken"
            }));
        }
        custom.clone()
    } else {
        loop {
            let code: String = rand::thread_rng()
                .sample_iter(&rand::distributions::Alphanumeric)
                .take(SHORT_LEN)
                .map(char::from)
                .collect();
            if !db.contains_key(&code).unwrap_or(false) {
                break code;
            }
        }
    };

    let link = Link {
        url: url.clone(),
        created: Utc::now().to_rfc3339(),
        clicks: 0,
    };

    let value = serde_json::to_vec(&link).unwrap();
    db.insert(short.as_bytes(), value).unwrap();

    HttpResponse::Created().json(ShortenResponse {
        short: short.clone(),
        original: url,
    })
}

/// GET /{short} — redirect + count click
#[get("/{short}")]
async fn redirect(
    data: web::Data<AppState>,
    path: web::Path<String>,
) -> HttpResponse {
    let short = path.into_inner();
    let db = data.db.lock().unwrap();

    match db.get(short.as_bytes()).unwrap() {
        Some(raw) => {
            let mut link: Link = serde_json::from_slice(&raw).unwrap();
            link.clicks += 1;
            let updated = serde_json::to_vec(&link).unwrap();
            db.insert(short.as_bytes(), updated).unwrap();
            HttpResponse::TemporaryRedirect()
                .append_header(("Location", link.url.clone()))
                .finish()
        }
        None => HttpResponse::NotFound().json(serde_json::json!({
            "error": "Link not found"
        })),
    }
}

/// GET /stats/{short} — view click stats
#[get("/stats/{short}")]
async fn stats(
    data: web::Data<AppState>,
    path: web::Path<String>,
) -> HttpResponse {
    let short = path.into_inner();
    let db = data.db.lock().unwrap();

    match db.get(short.as_bytes()).unwrap() {
        Some(raw) => {
            let link: Link = serde_json::from_slice(&raw).unwrap();
            HttpResponse::Ok().json(link)
        }
        None => HttpResponse::NotFound().json(serde_json::json!({
            "error": "Link not found"
        })),
    }
}

/// GET / — health check
#[get("/")]
async fn index() -> HttpResponse {
    HttpResponse::Ok().json(serde_json::json!({
        "service": "LinkWarden",
        "version": "0.1.0",
        "endpoints": {
            "POST /shorten": "Create short link",
            "GET /{short}": "Redirect",
            "GET /stats/{short}": "Click stats"
        }
    }))
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let db = sled::open("linkwarden.db").expect("Failed to open database");
    let data = web::Data::new(AppState {
        db: Mutex::new(db),
    });

    println!("🔗 LinkWarden starting on http://0.0.0.0:8080");

    HttpServer::new(move || {
        App::new()
            .app_data(data.clone())
            .service(index)
            .service(shorten)
            .service(redirect)
            .service(stats)
    })
    .bind("0.0.0.0:8080")?
    .run()
    .await
}

use axum::{routing::get, Json, Router};
use chrono::{SecondsFormat, Utc};
use serde_json::{json, Value};
use std::net::SocketAddr;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() {
    // Routes
    let app = Router::new()
        .route("/", get(root))
        .route("/healthz", get(health));

    // Bind 0.0.0.0:8080 so curl/ browser can reach it
    let addr = SocketAddr::from(([0, 0, 0, 0], 8080));
    println!("KYC service listening on http://{addr}");

    let listener = TcpListener::bind(addr).await.expect("Failed to bind address");
    axum::serve(listener, app)
        .await
        .expect("server failed");
}

// GET / -> your sample JSON payload
async fn root() -> Json<Value> {
    let now = Utc::now().to_rfc3339_opts(SecondsFormat::Micros, true);
    let party_id = uuid::Uuid::new_v4().to_string();
    let engagement_id = uuid::Uuid::new_v4().to_string();
    let kyc_case_id = uuid::Uuid::new_v4().to_string();

    Json(json!({
      "kyc_case": {
        "decision": null,
        "evidence": [],
        "for_engagement_id": engagement_id,
        "for_party_id": party_id,
        "kyc_case_id": kyc_case_id,
        "opened_at": now,
        "risk_assessment": null,
        "screening_results": [],
        "status": "Open"
      },
      "party": {
        "addresses": [
          {
            "city": "Luxembourg",
            "country": "LU",
            "line1": "1, Rue Example",
            "line2": null,
            "postal_code": null,
            "state": null,
            "type": "registered"
          }
        ],
        "created_at": now,
        "identifiers": [
          {
            "issuing_country": null,
            "type": "LEI",
            "value": "5493001KJTIIGC8Y1R12"
          }
        ],
        "incorporation": {
          "country": "LU",
          "date": null,
          "number": "B123456",
          "register": "RCS"
        },
        "kind": "LegalEntity",
        "legal_form": "SICAV",
        "legal_name": "Alpha Global Fund SICAV",
        "licenses": [],
        "party_id": party_id,
        "status": "Active",
        "tax_residencies": [],
        "updated_at": now
      }
    }))
}

// GET /healthz -> quick health check
async fn health() -> &'static str {
    "ok"
}

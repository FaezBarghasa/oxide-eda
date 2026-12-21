//! P4 judge — the Altium Vault protocol over `oxide-library-server`:
//! lifecycle state transitions + the part-request workflow.
//!
//! Same harness shape as `integration_db.rs`: in-memory SurrealDB,
//! bearer-token `TestRequest` calls through `configure_protected`.

use actix_web::http::StatusCode;
use actix_web::test::{self, TestRequest};
use actix_web::{App, web};
use oxide_library::component::{ComponentRow, DatasheetRef, PinPadOverride, PlmReserved};
use oxide_library::identity::{ComponentClass, InternalPn};
use oxide_library::lifecycle::LifecycleState;
use oxide_library::manufacturer::ManufacturerPart;
use oxide_library::param::ParamMap;
use oxide_library::primitive::PrimitiveRef;
use oxide_library_server::db::AppState;
use oxide_library_server::{API_TOKEN_ENV, BearerAuth, configure_protected, default_cors};
use uuid::Uuid;

const TEST_BEARER: &str = "test-bearer-token";

fn ensure_test_token() {
    // SAFETY: single set before any worker thread reads it (same
    // justification as integration_db.rs).
    unsafe {
        std::env::set_var(API_TOKEN_ENV, TEST_BEARER);
    }
}

fn bearer_header() -> String {
    format!("Bearer {TEST_BEARER}")
}

fn draft_row(internal_pn: &str) -> ComponentRow {
    let lib = Uuid::now_v7();
    ComponentRow {
        row_id: Uuid::now_v7(),
        internal_pn: InternalPn::new(internal_pn),
        class: ComponentClass::new("resistor"),
        datasheet: DatasheetRef::url("https://example.com/ds.pdf"),
        state: LifecycleState::Draft,
        symbol_ref: PrimitiveRef::new(lib, Uuid::now_v7()),
        footprint_ref: None,
        sim_ref: None,
        pin_map_overrides: Vec::<PinPadOverride>::new(),
        primary_mpn: ManufacturerPart::draft("Acme", format!("MPN-{internal_pn}")),
        alternates: Vec::new(),
        supply: Vec::new(),
        parameters: ParamMap::new(),
        plm: PlmReserved::default(),
        version: "0.0.1".into(),
        released: false,
        symbol_version: String::new(),
        footprint_version: String::new(),
        sim_version: String::new(),
        created: chrono::Utc::now(),
        updated: chrono::Utc::now(),
        content_hash: [0u8; 32],
    }
}

async fn fresh_state() -> AppState {
    ensure_test_token();
    let state = AppState::new_sqlite_memory().await.expect("memory state");
    state.migrate().await.expect("migrations apply");
    state
}

macro_rules! test_app {
    ($state:expr) => {
        test::init_service(
            App::new()
                .app_data(web::Data::new($state))
                .wrap(default_cors())
                .wrap(BearerAuth::new(Some(TEST_BEARER.to_string())))
                .configure(configure_protected),
        )
        .await
    };
}

// ─────────────────────────────────────────────────────────────────
// Lifecycle transitions
// ─────────────────────────────────────────────────────────────────

#[actix_web::test]
async fn lifecycle_walks_draft_to_obsolete() {
    let state = fresh_state().await;
    let app = test_app!(state.clone());
    let lib = Uuid::now_v7();
    let row = draft_row("VAULT-001");
    let table = "resistors";
    state.insert_row(lib, table, &row).await.expect("insert");

    for expected in ["InReview", "Released", "Deprecated", "Obsolete"] {
        let req = TestRequest::put()
            .uri(&format!(
                "/tables/{table}/rows/{}/lifecycle?library_id={lib}",
                row.row_id
            ))
            .insert_header(("authorization", bearer_header()))
            .insert_header(("content-type", "application/json"))
            .set_json(serde_json::json!({ "state": expected }))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::OK, "transition to {expected}");
        let body: serde_json::Value = test::read_body_json(resp).await;
        assert_eq!(body["state"], expected);
        assert_eq!(body["transitioned"], true);
    }

    // The stored row carries the terminal state.
    let stored = state
        .fetch_row(
            lib,
            table,
            oxide_library::identity::RowId::from_uuid(row.row_id),
        )
        .await
        .expect("fetch")
        .expect("row exists");
    assert_eq!(stored.state, LifecycleState::Obsolete);
}

#[actix_web::test]
async fn lifecycle_illegal_transition_conflicts() {
    let state = fresh_state().await;
    let app = test_app!(state.clone());
    let lib = Uuid::now_v7();
    let mut row = draft_row("VAULT-002");
    row.state = LifecycleState::Released;
    let table = "resistors";
    state.insert_row(lib, table, &row).await.expect("insert");

    // Released → Draft is backwards: 409, row untouched.
    let req = TestRequest::put()
        .uri(&format!(
            "/tables/{table}/rows/{}/lifecycle?library_id={lib}",
            row.row_id
        ))
        .insert_header(("authorization", bearer_header()))
        .insert_header(("content-type", "application/json"))
        .set_json(serde_json::json!({ "state": "Draft" }))
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::CONFLICT);
    let stored = state
        .fetch_row(
            lib,
            table,
            oxide_library::identity::RowId::from_uuid(row.row_id),
        )
        .await
        .expect("fetch")
        .expect("row exists");
    assert_eq!(stored.state, LifecycleState::Released);

    // Unknown row → 404.
    let req = TestRequest::put()
        .uri(&format!(
            "/tables/{table}/rows/{}/lifecycle?library_id={lib}",
            Uuid::now_v7()
        ))
        .insert_header(("authorization", bearer_header()))
        .insert_header(("content-type", "application/json"))
        .set_json(serde_json::json!({ "state": "Released" }))
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
}

// ─────────────────────────────────────────────────────────────────
// Part requests
// ─────────────────────────────────────────────────────────────────

#[actix_web::test]
async fn part_request_round_trip_opens_lists_and_approves() {
    let state = fresh_state().await;
    let app = test_app!(state.clone());
    let lib = Uuid::now_v7();

    // POST — open a request.
    let req = TestRequest::post()
        .uri(&format!("/part-requests?library_id={lib}"))
        .insert_header(("authorization", bearer_header()))
        .insert_header(("content-type", "application/json"))
        .set_json(serde_json::json!({
            "requested_pn": "TPS7A20-3.3",
            "class": "ldo",
            "manufacturer": "TI",
            "mpn_hint": "TPS7A2033PDBVR",
            "requester": "designer-1",
            "note": "Need a 3.3V LDO for the sensor node.",
        }))
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::CREATED);
    let created: serde_json::Value = test::read_body_json(resp).await;
    let request_id: Uuid =
        serde_json::from_value(created["request_id"].clone()).expect("request_id uuid");
    assert_eq!(created["status"], "open");
    assert_eq!(created["requested_pn"], "TPS7A20-3.3");

    // GET — the request is listed while open.
    let req = TestRequest::get()
        .uri(&format!("/part-requests?library_id={lib}&status=open"))
        .insert_header(("authorization", bearer_header()))
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::OK);
    let listed: Vec<serde_json::Value> = test::read_body_json(resp).await;
    assert_eq!(listed.len(), 1);

    // PUT approve — materialises a Draft row + flips the request.
    let req = TestRequest::put()
        .uri(&format!(
            "/part-requests/{request_id}/approve?library_id={lib}"
        ))
        .insert_header(("authorization", bearer_header()))
        .insert_header(("content-type", "application/json"))
        .set_json(serde_json::json!({}))
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::OK);
    let approved: serde_json::Value = test::read_body_json(resp).await;
    let row_id: Uuid = serde_json::from_value(approved["row_id"].clone()).expect("row_id uuid");
    assert_eq!(approved["table"], "components");

    // The materialised row exists, in Draft state, with the hint MPN.
    let row = state
        .fetch_row(
            lib,
            "components",
            oxide_library::identity::RowId::from_uuid(row_id),
        )
        .await
        .expect("fetch")
        .expect("approved row materialised");
    assert_eq!(row.state, LifecycleState::Draft);
    assert_eq!(row.internal_pn.as_str(), "TPS7A20-3.3");
    assert_eq!(row.primary_mpn.mpn, "TPS7A2033PDBVR");

    // The request is now approved; approving twice conflicts.
    let listed_open: Vec<serde_json::Value> = {
        let req = TestRequest::get()
            .uri(&format!("/part-requests?library_id={lib}&status=open"))
            .insert_header(("authorization", bearer_header()))
            .to_request();
        let resp = test::call_service(&app, req).await;
        test::read_body_json(resp).await
    };
    assert!(
        listed_open.is_empty(),
        "approved request leaves the open list"
    );

    let req = TestRequest::put()
        .uri(&format!(
            "/part-requests/{request_id}/approve?library_id={lib}"
        ))
        .insert_header(("authorization", bearer_header()))
        .insert_header(("content-type", "application/json"))
        .set_json(serde_json::json!({}))
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(
        resp.status(),
        StatusCode::CONFLICT,
        "double approve conflicts"
    );
}

#[actix_web::test]
async fn part_request_rejects_empty_fields() {
    let state = fresh_state().await;
    let app = test_app!(state.clone());
    let lib = Uuid::now_v7();
    let req = TestRequest::post()
        .uri(&format!("/part-requests?library_id={lib}"))
        .insert_header(("authorization", bearer_header()))
        .insert_header(("content-type", "application/json"))
        .set_json(serde_json::json!({ "requested_pn": "  ", "requester": "x" }))
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
}

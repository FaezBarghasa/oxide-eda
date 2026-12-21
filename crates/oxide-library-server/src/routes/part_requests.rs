//! `/part-requests` — Altium Vault part-request workflow (P4).
//!
//! A designer requests a new part; the librarian approves it and the
//! request materialises as a Draft [`ComponentRow`](oxide_library::component::ComponentRow)
//! inside the requested category table.
//!
//! ```text
//! POST /part-requests?library_id=<uuid>
//!     body = { "requested_pn", "class", "requester",
//!              "manufacturer"?, "mpn_hint"?, "note"?, "table_name"? }
//!     → 201 + the stored PartRequest (status "open")
//! GET  /part-requests?library_id=<uuid>[&status=open|approved]
//!     → Vec<PartRequest>
//! PUT  /part-requests/{request_id}/approve?library_id=<uuid>
//!     body = { "symbol_uuid"?, "footprint_uuid"?, "sim_uuid"? }
//!     → 200 { "row_id", "request" } — the materialised Draft row id
//! ```
//!
//! Approval mints the row with `state: Draft` (the lifecycle route
//! walks it up from there) and a `PrimitiveRef` per optional binding —
//! an omitted binding is a freshly minted placeholder ref the librarian
//! rebinds through the normal `PUT` row route.

use actix_web::{HttpResponse, web};
use oxide_library::component::{ComponentRow, DatasheetRef, PinPadOverride, PlmReserved};
use oxide_library::identity::{ComponentClass, InternalPn};
use oxide_library::lifecycle::LifecycleState;
use oxide_library::manufacturer::ManufacturerPart;
use oxide_library::param::ParamMap;
use oxide_library::primitive::PrimitiveRef;
use serde::Deserialize;
use uuid::Uuid;

use crate::db::{AppState, PartRequest, PartRequestStatus};
use crate::routes::error::ApiError;

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::resource("/part-requests")
            .route(web::post().to(create_part_request))
            .route(web::get().to(list_part_requests)),
    )
    .service(
        web::resource("/part-requests/{request_id}/approve")
            .route(web::put().to(approve_part_request)),
    );
}

#[derive(Debug, Deserialize)]
pub struct CreateBody {
    pub requested_pn: String,
    #[serde(default)]
    pub class: Option<String>,
    #[serde(default)]
    pub manufacturer: Option<String>,
    #[serde(default)]
    pub mpn_hint: Option<String>,
    pub requester: String,
    #[serde(default)]
    pub note: Option<String>,
    #[serde(default)]
    pub table_name: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct LibraryQuery {
    pub library_id: Uuid,
}

#[derive(Debug, Deserialize)]
pub struct ListQuery {
    pub library_id: Uuid,
    #[serde(default)]
    pub status: Option<String>,
}

async fn create_part_request(
    state: web::Data<AppState>,
    query: web::Query<LibraryQuery>,
    body: web::Json<CreateBody>,
) -> Result<HttpResponse, ApiError> {
    if body.requested_pn.trim().is_empty() {
        return Err(ApiError::bad_request("requested_pn is empty"));
    }
    if body.requester.trim().is_empty() {
        return Err(ApiError::bad_request("requester is empty"));
    }
    let request = PartRequest {
        request_id: Uuid::now_v7(),
        library_id: query.library_id,
        requested_pn: body.requested_pn.clone(),
        class: body
            .class
            .clone()
            .unwrap_or_else(|| "component".to_string()),
        manufacturer: body.manufacturer.clone(),
        mpn_hint: body.mpn_hint.clone(),
        requester: body.requester.clone(),
        note: body.note.clone(),
        table_name: body
            .table_name
            .clone()
            .unwrap_or_else(|| "components".to_string()),
        status: PartRequestStatus::Open,
        created_at: chrono::Utc::now().to_rfc3339(),
        updated_at: chrono::Utc::now().to_rfc3339(),
        approved_row_id: None,
    };
    state.insert_part_request(&request).await?;
    Ok(HttpResponse::Created().json(&request))
}

#[derive(Debug, Deserialize)]
pub struct ApproveBody {
    /// Bind the materialised row to this existing symbol instead of a
    /// placeholder ref.
    #[serde(default)]
    pub symbol_uuid: Option<Uuid>,
    #[serde(default)]
    pub footprint_uuid: Option<Uuid>,
    #[serde(default)]
    pub sim_uuid: Option<Uuid>,
}

async fn list_part_requests(
    state: web::Data<AppState>,
    query: web::Query<ListQuery>,
) -> Result<HttpResponse, ApiError> {
    let status = query.status.as_deref();
    if let Some(st) = status
        && st != "open"
        && st != "approved"
    {
        return Err(ApiError::bad_request(format!(
            "status must be open|approved, got {st:?}"
        )));
    }
    let requests = state.list_part_requests(query.library_id, status).await?;
    Ok(HttpResponse::Ok().json(&requests))
}

async fn approve_part_request(
    state: web::Data<AppState>,
    request_id: web::Path<Uuid>,
    query: web::Query<LibraryQuery>,
    body: web::Json<ApproveBody>,
) -> Result<HttpResponse, ApiError> {
    let Some(mut request) = state
        .fetch_part_request(query.library_id, *request_id)
        .await?
    else {
        return Err(ApiError::not_found("part request"));
    };
    if request.status == PartRequestStatus::Approved {
        return Err(ApiError::conflict("part request already approved"));
    }

    // Materialise the requested row in Draft state. Optional bindings
    // become placeholder refs (documented at the module head) so the
    // row satisfies `ComponentRow`'s required `symbol_ref` /
    // `primary_mpn` fields from day one.
    let row_id = Uuid::now_v7();
    let row = ComponentRow {
        row_id,
        internal_pn: InternalPn::new(request.requested_pn.clone()),
        class: ComponentClass::new(request.class.clone()),
        datasheet: DatasheetRef::url(String::new()),
        state: LifecycleState::Draft,
        symbol_ref: PrimitiveRef::new(
            query.library_id,
            body.symbol_uuid.unwrap_or_else(Uuid::now_v7),
        ),
        footprint_ref: body
            .footprint_uuid
            .map(|u| PrimitiveRef::new(query.library_id, u)),
        sim_ref: body
            .sim_uuid
            .map(|u| PrimitiveRef::new(query.library_id, u)),
        pin_map_overrides: Vec::<PinPadOverride>::new(),
        primary_mpn: ManufacturerPart::draft(
            request.manufacturer.clone().unwrap_or_default(),
            request
                .mpn_hint
                .clone()
                .unwrap_or_else(|| request.requested_pn.clone()),
        ),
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
    };
    let table = request.table_name.clone();
    state.insert_row(query.library_id, &table, &row).await?;

    request.status = PartRequestStatus::Approved;
    request.approved_row_id = Some(row_id);
    request.updated_at = chrono::Utc::now().to_rfc3339();
    state
        .approve_part_request(query.library_id, &request)
        .await?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "row_id": row_id,
        "table": table,
        "request": request,
    })))
}

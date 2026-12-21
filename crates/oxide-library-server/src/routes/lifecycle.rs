//! `/tables/:name/rows/:row_id/lifecycle` — Altium Vault lifecycle
//! state transitions (P4).
//!
//! A Vault item walks the lifecycle states below. The transition table
//! is deliberately strict — moving backwards from `Released` or out of
//! terminal `Obsolete` is a conflict, not a silent overwrite:
//!
//! ```text
//! Draft      → InReview | Released        (review gate, or no-review libs)
//! InReview   → Draft (rejected) | Released
//! Released   → Deprecated | Obsolete
//! Deprecated → Obsolete
//! Obsolete   → (terminal)
//! ```
//!
//! ```text
//! PUT /tables/:name/rows/:row_id/lifecycle?library_id=<uuid>
//!     body = { "state": "Released" }
//! ```
//!
//! Wire state names are the `LifecycleState` variant names (no serde
//! rename — `Draft`, `InReview`, `Released`, `Deprecated`, `Obsolete`).

use actix_web::{HttpResponse, web};
use oxide_library::identity::RowId;
use oxide_library::lifecycle::LifecycleState;
use serde::Deserialize;
use uuid::Uuid;

use crate::db::AppState;
use crate::routes::error::ApiError;

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::resource("/tables/{name}/rows/{row_id}/lifecycle")
            .route(web::put().to(set_lifecycle_state)),
    );
}

#[derive(Debug, Deserialize)]
pub struct LifecycleBody {
    pub state: LifecycleState,
}

#[derive(Debug, Deserialize)]
pub struct LifecycleQuery {
    pub library_id: Uuid,
}

/// The legal transition table — see the module doc.
fn legal_transition(from: LifecycleState, to: LifecycleState) -> bool {
    matches!(
        (from, to),
        (LifecycleState::Draft, LifecycleState::InReview)
            | (LifecycleState::Draft, LifecycleState::Released)
            | (LifecycleState::InReview, LifecycleState::Draft)
            | (LifecycleState::InReview, LifecycleState::Released)
            | (LifecycleState::Released, LifecycleState::Deprecated)
            | (LifecycleState::Released, LifecycleState::Obsolete)
            | (LifecycleState::Deprecated, LifecycleState::Obsolete)
    )
}

#[derive(Debug, Deserialize)]
pub struct PathParams {
    name: String,
    row_id: Uuid,
}

async fn set_lifecycle_state(
    state: web::Data<AppState>,
    params: web::Path<PathParams>,
    query: web::Query<LifecycleQuery>,
    body: web::Json<LifecycleBody>,
) -> Result<HttpResponse, ApiError> {
    let row_id = RowId::from_uuid(params.row_id);
    let Some(mut row) = state
        .fetch_row(query.library_id, &params.name, row_id)
        .await?
    else {
        return Err(ApiError::not_found("row"));
    };

    let from = row.state;
    let to = body.state;
    if from == to {
        // Idempotent — a repeated PUT is a no-op, not an error.
        return Ok(HttpResponse::Ok().json(serde_json::json!({
            "state": to,
            "transitioned": false,
        })));
    }
    if !legal_transition(from, to) {
        return Err(ApiError::conflict(format!(
            "illegal lifecycle transition {from:?} → {to:?}"
        )));
    }

    row.state = to;
    row.updated = chrono::Utc::now();
    if !state
        .update_row(query.library_id, &params.name, &row)
        .await?
    {
        return Err(ApiError::not_found("row"));
    }
    Ok(HttpResponse::Ok().json(serde_json::json!({
        "state": to,
        "transitioned": true,
    })))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transition_table_pins_the_vault_walk() {
        use LifecycleState::{Deprecated, Draft, InReview, Obsolete, Released};
        assert!(legal_transition(Draft, InReview));
        assert!(legal_transition(Draft, Released));
        assert!(legal_transition(InReview, Draft));
        assert!(legal_transition(InReview, Released));
        assert!(legal_transition(Released, Deprecated));
        assert!(legal_transition(Released, Obsolete));
        assert!(legal_transition(Deprecated, Obsolete));
        // Backwards from Released, out of Obsolete, and skipping to
        // Deprecated-from-Draft are all conflicts.
        assert!(!legal_transition(Released, Draft));
        assert!(!legal_transition(Released, InReview));
        assert!(!legal_transition(Obsolete, Released));
        assert!(!legal_transition(Draft, Deprecated));
        assert!(!legal_transition(InReview, Obsolete));
    }
}

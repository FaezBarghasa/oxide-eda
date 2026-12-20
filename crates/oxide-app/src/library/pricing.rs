//! B10 — ActiveBOM pricing write-back: the row-binding loop behind the
//! Library Browser's "Refresh Pricing" and "Refresh All Pricing"
//! commands (the Stage 18 stubs in `dispatch/library/browser/grid.rs`).
//!
//! For a row's primary MPN the loop queries every configured
//! distributor — LCSC and JLCPCB are keyless; Mouser when the OS
//! keyring holds a key; DigiKey when OAuth-connected — and merges the
//! price breaks into one [`PricingSnapshot`] keyed by distributor
//! name. The snapshot is written back into
//! [`LibraryBrowserState::pricing`](super::state::LibraryBrowserState)
//! and rendered in the preview pane.
//!
//! **Offline-first invariant:** every adapter checks its
//! [`DistributorCache`] before touching the network, and this loop
//! additionally falls back to the cached part's own `pricing` when a
//! live `refresh_pricing` fails — so a refresh with no connectivity
//! still returns the last cached pricing instead of an error.

use std::collections::BTreeMap;

use oxide_library::distributor::{DistributorAdapter, DistributorSource, PricingSnapshot};
use oxide_library::distributors::cache::DistributorCache;
use oxide_library::distributors::digikey::{DigiKeyAdapter, DigiKeyAuth};
use oxide_library::distributors::jlcpcb::JlcpcbAdapter;
use oxide_library::distributors::keyring::KeyringStore;
use oxide_library::distributors::lcsc::LcscAdapter;
use oxide_library::distributors::mouser::MouserAdapter;

use super::state::DistributorSettings;

/// Mouser keyword-search endpoint — the same URL the Settings dialog's
/// "Test" flow uses (`dispatch/library/settings.rs`).
const MOUSER_SEARCH_URL: &str = "https://api.mouser.com/api/v1/search/keyword";

/// DigiKey redirect URI for the *refresh* path. The OAuth handshake
/// binds a random-port callback listener; a token refresh (grant_type
/// = refresh_token) carries no redirect, so any valid loopback URL
/// satisfies `RedirectUrl::new`.
const DIGIKEY_REFRESH_REDIRECT: &str = "http://127.0.0.1/callback";

/// Build the distributor adapters available for a pricing refresh, in
/// the user's preferred order. Adapters whose credentials are missing
/// are skipped, not errored — a refresh degrades to the keyless
/// distributors rather than failing wholesale.
pub fn configured_adapters(
    settings: &DistributorSettings,
    cache: Option<DistributorCache>,
) -> Vec<Box<dyn DistributorAdapter>> {
    let mut adapters: Vec<Box<dyn DistributorAdapter>> = Vec::new();

    for source in &settings.preferred_order {
        match source {
            DistributorSource::DigiKey => {
                // Only when OAuth-connected AND the client credentials
                // are present in the environment.
                let connected = settings.digikey_account_email.is_some();
                let (Ok(id), Ok(secret)) = (
                    std::env::var(super::settings::digikey_oauth::ENV_CLIENT_ID),
                    std::env::var(super::settings::digikey_oauth::ENV_CLIENT_SECRET),
                ) else {
                    continue;
                };
                if connected
                    && let Ok(auth) = DigiKeyAuth::new(id, secret, DIGIKEY_REFRESH_REDIRECT)
                {
                    adapters.push(Box::new(DigiKeyAdapter::new(auth, cache.clone())));
                }
            }
            DistributorSource::Mouser => {
                // Keyring first (the persistent store the Settings
                // dialog writes to); the settings buffer is the
                // fallback for keyring-less environments (MD-17).
                let key = KeyringStore::for_provider("mouser", "default")
                    .ok()
                    .and_then(|store| store.get_secret().ok())
                    .filter(|k| !k.is_empty())
                    .or_else(|| {
                        let buf = settings.mouser_api_key_buf.trim();
                        if buf.is_empty() {
                            None
                        } else {
                            Some(buf.to_string())
                        }
                    });
                if let Some(key) = key {
                    adapters.push(Box::new(MouserAdapter::with_api_key(
                        MOUSER_SEARCH_URL,
                        key,
                        cache.clone(),
                    )));
                }
            }
            DistributorSource::Lcsc => {
                adapters.push(Box::new(LcscAdapter::new(cache.clone())));
            }
            DistributorSource::Jlcpcb => {
                adapters.push(Box::new(JlcpcbAdapter::new(cache.clone())));
            }
            // Octopart / Oemsecrets / Other have no adapter yet —
            // silently skipped, same as missing credentials.
            _ => {}
        }
    }

    adapters
}

/// The row-binding loop: look up `mpn` at every configured distributor
/// and merge the price breaks into one snapshot.
///
/// Returns `Err` only when *no* distributor yielded pricing — the
/// caller then surfaces the joined error reasons. Per-distributor
/// failures never abort the loop (one dead distributor must not hide
/// the other three's prices).
pub fn refresh_row_pricing(
    mpn: &str,
    settings: &DistributorSettings,
    cache: Option<DistributorCache>,
) -> Result<PricingSnapshot, String> {
    let adapters = configured_adapters(settings, cache);
    if adapters.is_empty() {
        return Err(
            "no distributors configured — connect DigiKey or add a Mouser API key".to_string(),
        );
    }

    let mut by_distributor: BTreeMap<String, Vec<oxide_library::distributor::PriceBreak>> =
        BTreeMap::new();
    let mut errors: Vec<String> = Vec::new();

    for adapter in &adapters {
        let name = adapter.name();
        match adapter.lookup_by_mpn(mpn) {
            Ok(parts) => match parts.first() {
                Some(part) => {
                    // Live pricing first; on failure fall back to the
                    // cached part's own pricing (offline-first).
                    let result = adapter
                        .refresh_pricing(part)
                        .or_else(|e| match &part.pricing {
                            Some(cached) => Ok(cached.clone()),
                            None => Err(e),
                        });
                    match result {
                        Ok(snapshot) => {
                            if let Some(breaks) =
                                snapshot.by_distributor.get(name).filter(|b| !b.is_empty())
                            {
                                by_distributor.insert(name.to_string(), breaks.clone());
                            }
                        }
                        Err(e) => errors.push(format!("{name}: {e}")),
                    }
                }
                None => errors.push(format!("{name}: MPN not found")),
            },
            Err(e) => errors.push(format!("{name}: {e}")),
        }
    }

    if by_distributor.is_empty() {
        return Err(errors.join("; "));
    }

    Ok(PricingSnapshot {
        captured_at: chrono::Utc::now(),
        by_distributor,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use oxide_library::distributor::{PriceBreak, PricingSnapshot};
    use oxide_library::distributors::cache::DistributorCache;

    fn test_settings() -> DistributorSettings {
        DistributorSettings::default()
    }

    /// Offline-first judge: a pre-seeded cache answers a refresh with
    /// no network at all, and the snapshot is non-empty.
    #[test]
    fn refresh_returns_cached_pricing_offline() {
        let dir = std::env::temp_dir().join(format!("oxide-pricing-test-{}", uuid::Uuid::new_v4()));
        let cache = DistributorCache::with_root(&dir).expect("cache root");

        // Seed the LCSC cache entry the way a live refresh would have.
        let part = oxide_library::distributor::DistributorPart {
            mpn: "RC0805FR-0710KL".to_string(),
            manufacturer: "Yageo".to_string(),
            description: "10k 1% 0805".to_string(),
            datasheet_url: None,
            footprint_hint: None,
            parameters: Default::default(),
            pricing: Some(PricingSnapshot {
                captured_at: chrono::Utc::now(),
                by_distributor: BTreeMap::from([(
                    "LCSC".to_string(),
                    vec![PriceBreak {
                        qty: 10,
                        unit_price_usd: 0.0042,
                    }],
                )]),
            }),
            stock: Some(50_000),
            source: DistributorSource::Lcsc,
            captured_at: chrono::Utc::now(),
            extra: Default::default(),
        };
        cache.put("lcsc", &part).expect("seed LCSC cache entry");

        let settings = test_settings();
        // Only LCSC is keyless-configured in defaults; the seeded
        // cache makes the refresh succeed with zero network.
        let result = refresh_row_pricing("RC0805FR-0710KL", &settings, Some(cache.clone()));

        // LCSC's refresh_pricing re-queries (network), so offline it
        // errors — but the offline-first fallback must return the
        // cached pricing instead of propagating the error.
        let snapshot = result.expect("offline refresh falls back to cached pricing");
        let lcsc = snapshot
            .by_distributor
            .get("LCSC")
            .expect("LCSC pricing present");
        assert!(!lcsc.is_empty(), "pricing snapshot is non-empty");
        assert!(
            (lcsc[0].unit_price_usd - 0.0042).abs() < f64::EPSILON,
            "cached price break survived: {:?}",
            lcsc
        );

        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The no-configured-distributor path errors honestly instead of
    /// returning an empty snapshot.
    #[test]
    fn refresh_errors_when_no_distributor_configured() {
        let mut settings = test_settings();
        // Clear the keyless defaults so nothing is configured.
        settings.preferred_order.clear();
        let err = refresh_row_pricing("ANY", &settings, None)
            .expect_err("empty preferred order must error");
        assert!(
            err.contains("no distributors configured"),
            "honest error: {err}"
        );
    }

    /// `configured_adapters` honours preferred order and skips
    /// uncredentialed distributors.
    #[test]
    fn configured_adapters_skips_uncredentialed() {
        let settings = test_settings();
        let adapters = configured_adapters(&settings, None);
        let names: Vec<&str> = adapters.iter().map(|a| a.name()).collect();
        // Defaults: DigiKey (not connected, no env creds) skipped;
        // Mouser (no key) skipped; LCSC + JLCPCB keyless — present.
        assert!(
            !names.contains(&"DigiKey"),
            "unconnected DigiKey must be skipped: {names:?}"
        );
        assert!(
            !names.contains(&"Mouser"),
            "keyless Mouser must be skipped: {names:?}"
        );
        assert!(names.contains(&"LCSC"), "LCSC is keyless: {names:?}");
        assert!(names.contains(&"JLCPCB"), "JLCPCB is keyless: {names:?}");
    }
}

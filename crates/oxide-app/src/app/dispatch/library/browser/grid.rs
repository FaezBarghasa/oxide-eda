//! Library Browser grid-interaction handlers — active-table / row
//! selection, search, sort, per-cell edit buffers, the lifecycle and
//! class filters, and the distributor pricing-refresh stubs.
//!
//! Extracted verbatim from the library dispatcher (`dispatch/library`);
//! pure code motion, zero behaviour change.

use super::*;

impl Oxide {
    /// Active table change inside a Library Browser tab.
    pub(in crate::app::dispatch::library) fn handle_browser_select_table(
        &mut self,
        library_path: std::path::PathBuf,
        table: String,
    ) -> Task<Message> {
        if let Some(state) = self.library.library_browsers.get_mut(&library_path) {
            state.active_table = Some(table);
            state.selected_row = None;
        }
        Task::none()
    }

    /// Search-buffer edit inside a Library Browser tab.
    pub(in crate::app::dispatch::library) fn handle_browser_search_changed(
        &mut self,
        library_path: std::path::PathBuf,
        value: String,
    ) -> Task<Message> {
        if let Some(state) = self.library.library_browsers.get_mut(&library_path) {
            state.search = value.clone();
        }
        // Write-through so reopening this library next session
        // restores the same filter — UX_IMPROVEMENTS §1.1.
        // Per-path scoping prevents two libraries from
        // sharing the same search term.
        crate::fonts::write_library_browser_search(&library_path, &value);
        Task::none()
    }

    /// Column-header click — toggles sort direction on the matching key.
    pub(in crate::app::dispatch::library) fn handle_browser_sort_column(
        &mut self,
        library_path: std::path::PathBuf,
        column_key: String,
    ) -> Task<Message> {
        if let Some(state) = self.library.library_browsers.get_mut(&library_path) {
            state.toggle_sort(column_key);
        }
        Task::none()
    }

    /// Row click inside the browser grid.
    pub(in crate::app::dispatch::library) fn handle_browser_select_row(
        &mut self,
        library_path: std::path::PathBuf,
        table: String,
        row_id: RowId,
    ) -> Task<Message> {
        if let Some(state) = self.library.library_browsers.get_mut(&library_path) {
            // Switch active table when the click lands on a row
            // in a different table — keeps the preview pane and
            // selection coherent.
            state.active_table = Some(table);
            state.selected_row = Some(row_id);
        }
        Task::none()
    }

    /// User dismissed the delete confirm modal without deleting.
    pub(in crate::app::dispatch::library) fn handle_browser_delete_row_cancel(
        &mut self,
        library_path: std::path::PathBuf,
    ) -> Task<Message> {
        if let Some(state) = self.library.library_browsers.get_mut(&library_path) {
            state.delete_confirm = None;
        }
        Task::none()
    }

    /// Live edit of a cell in the browser grid — updates the per-cell
    /// edit buffer.
    pub(in crate::app::dispatch::library) fn handle_browser_cell_edit(
        &mut self,
        library_path: std::path::PathBuf,
        row_id: RowId,
        column: String,
        value: String,
    ) -> Task<Message> {
        if let Some(state) = self.library.library_browsers.get_mut(&library_path) {
            state.cell_edit.insert((row_id, column), value);
        }
        Task::none()
    }

    /// Drop the per-cell edit buffer (Esc).
    pub(in crate::app::dispatch::library) fn handle_browser_cell_cancel(
        &mut self,
        library_path: std::path::PathBuf,
        row_id: RowId,
        column: String,
    ) -> Task<Message> {
        if let Some(state) = self.library.library_browsers.get_mut(&library_path) {
            state.cell_edit.remove(&(row_id, column));
        }
        Task::none()
    }

    /// Pick a lifecycle filter mode for the active Library Browser tab.
    pub(in crate::app::dispatch::library) fn handle_browser_set_lifecycle_filter(
        &mut self,
        library_path: std::path::PathBuf,
        filter: crate::library::state::LifecycleFilter,
    ) -> Task<Message> {
        if let Some(state) = self.library.library_browsers.get_mut(&library_path) {
            state.lifecycle_filter = filter;
            // Drop the row selection so we never end up with a
            // selected row that the new filter has just hidden
            // — the side preview pane would otherwise render
            // a row the user can no longer see in the grid.
            state.selected_row = None;
        }
        Task::none()
    }

    /// Toggle the per-class filter.
    pub(in crate::app::dispatch::library) fn handle_browser_class_filter_clicked(
        &mut self,
        library_path: std::path::PathBuf,
        key: String,
    ) -> Task<Message> {
        if let Some(state) = self.library.library_browsers.get_mut(&library_path) {
            state.class_filter = match state.class_filter.as_deref() {
                Some(current) if current == key => None,
                _ => Some(key.clone()),
            };
            // Reset selected_row in case the previously-selected row
            // is filtered out.
            state.selected_row = None;
        }
        Task::none()
    }

    /// Right-click on a Library Browser row → "Refresh Pricing".
    /// B10: the row-binding loop — look the row's primary MPN up at
    /// every configured distributor and write the merged
    /// [`PricingSnapshot`](oxide_library::distributor::PricingSnapshot)
    /// back into `LibraryBrowserState::pricing` via
    /// `BrowserPricingRefreshed`.
    pub(in crate::app::dispatch::library) fn handle_browser_refresh_pricing(
        &mut self,
        library_path: std::path::PathBuf,
        table: String,
        row_id: RowId,
    ) -> Task<Message> {
        // Row binding: the primary MPN is the query key for every
        // distributor. A row without one (or not in the cache) has
        // nothing to query — log and stop, no task.
        let mpn = self
            .library
            .library_at(&library_path)
            .and_then(|lib| lib.tables.get(&table))
            .and_then(|rows| {
                rows.iter()
                    .find(|r| RowId::from_uuid(r.row_id) == row_id)
                    .map(|row| row.primary_mpn.mpn.clone())
            });
        let Some(mpn) = mpn else {
            tracing::warn!(
                target: "oxide::library",
                path = %library_path.display(),
                table = %table,
                row = %row_id,
                "Refresh Pricing: row has no cached primary MPN"
            );
            return Task::none();
        };

        let settings = self.library.settings.clone();
        // Offline-first: the cache is the fallback layer inside every
        // adapter and inside `refresh_row_pricing` itself.
        let cache = oxide_library::distributors::cache::DistributorCache::default_root().ok();

        Task::perform(
            async move {
                // Network + throttle live on the worker thread — the
                // adapters are blocking-reqwest based.
                tokio::task::spawn_blocking(move || {
                    crate::library::pricing::refresh_row_pricing(&mpn, &settings, cache)
                })
                .await
                .unwrap_or_else(|e| Err(format!("worker thread panicked: {e}")))
            },
            move |result| {
                Message::Library(LibraryMessage::BrowserPricingRefreshed {
                    library_path,
                    row_id,
                    result,
                })
            },
        )
    }

    /// Library node right-click → "Refresh All Pricing". B10: queues
    /// every cached row's MPN through the same row-binding loop. One
    /// bounded worker task for the whole library (the adapters
    /// self-throttle), never one spawn per row — the producer rate
    /// can't exceed the consumer rate.
    pub(in crate::app::dispatch::library) fn handle_library_refresh_all_pricing(
        &mut self,
        library_path: std::path::PathBuf,
    ) -> Task<Message> {
        let mut pairs: Vec<(RowId, String)> = Vec::new();
        if let Some(lib) = self.library.library_at(&library_path) {
            for rows in lib.tables.values() {
                for row in rows {
                    if !row.primary_mpn.mpn.is_empty() {
                        pairs.push((RowId::from_uuid(row.row_id), row.primary_mpn.mpn.clone()));
                    }
                }
            }
        }
        if pairs.is_empty() {
            tracing::info!(
                target: "oxide::library",
                path = %library_path.display(),
                "Refresh All Pricing: no rows with an MPN to refresh"
            );
            return Task::none();
        }

        let count = pairs.len();
        let settings = self.library.settings.clone();
        let cache = oxide_library::distributors::cache::DistributorCache::default_root().ok();

        tracing::info!(
            target: "oxide::library",
            path = %library_path.display(),
            rows = count,
            "Refresh All Pricing: starting"
        );

        Task::perform(
            async move {
                tokio::task::spawn_blocking(move || {
                    pairs
                        .into_iter()
                        .map(|(id, mpn)| {
                            (
                                id,
                                crate::library::pricing::refresh_row_pricing(
                                    &mpn,
                                    &settings,
                                    cache.clone(),
                                ),
                            )
                        })
                        .collect()
                })
                .await
                .unwrap_or_default()
            },
            move |results| {
                Message::Library(LibraryMessage::LibraryAllPricingRefreshed {
                    library_path,
                    results,
                })
            },
        )
    }
}

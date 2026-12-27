use super::DomGrid;
use ui_grid_core::{
    models::GridSavedState,
    pinning::build_initial_pinned_state,
    state::{BuildGridSavedStateContext, build_grid_saved_state},
};

pub(super) struct Snapshot {
    state: GridSavedState,
    collapsed: std::collections::BTreeMap<String, bool>,
    selected: Vec<String>,
    paginated: bool,
}

impl DomGrid {
    pub(super) fn save(&mut self) {
        self.refresh();
        let ctx = &self.ctx;
        self.saved = Some(Snapshot {
            collapsed: ctx.collapsed_groups.clone(),
            state: build_grid_saved_state(BuildGridSavedStateContext {
                column_order: self.column_order.clone(),
                active_filters: ctx.active_filters.clone(),
                sort_state: ctx.sort_state.clone(),
                group_by_columns: ctx.group_by_columns.clone(),
                current_page: ctx.current_page,
                page_size: ctx.page_size,
                total_items: self.total,
                expanded_rows: ctx.expanded_rows.clone(),
                expanded_tree_rows: ctx.expanded_tree_rows.clone(),
                pinned_columns: build_initial_pinned_state(&ctx.columns),
                column_width_overrides: ctx
                    .columns
                    .iter()
                    .filter_map(|c| c.width.clone().map(|w| (c.name.clone(), w)))
                    .collect(),
            }),
            selected: self
                .selected
                .iter()
                .map(|&i| self.keys[i].clone())
                .collect(),
            paginated: ctx.options.enable_pagination,
        });
    }
    pub(super) fn restore(&mut self) -> Result<(), &'static str> {
        let snapshot = self.saved.as_ref().ok_or("no saved state")?;
        let state = &snapshot.state;
        if !state.grouping.is_empty() && !self.parents.is_empty() {
            return Err("tree and grouping are mutually exclusive");
        }
        let ctx = &mut self.ctx;
        ctx.active_filters = state.filters.clone();
        ctx.sort_state = state.sort.clone().unwrap_or_default();
        ctx.group_by_columns = state.grouping.clone();
        ctx.collapsed_groups = snapshot.collapsed.clone();
        ctx.expanded_tree_rows = state.tree_view.clone();
        self.transient.clear();
        if self.details {
            ctx.expanded_rows = state.expandable.clone();
        }
        if let Some(page) = &state.pagination {
            ctx.current_page = page.pagination_current_page;
            ctx.options.enable_pagination = snapshot.paginated;
            ctx.page_size = if snapshot.paginated {
                page.pagination_page_size
            } else {
                0
            };
        }
        for c in &mut ctx.columns {
            let side = state.pinning.get(&c.name).map(String::as_str);
            c.pinned_left = side == Some("left");
            c.pinned_right = side == Some("right");
            c.width = state.column_width_overrides.get(&c.name).cloned();
        }
        self.column_order.sort_by_key(|name| {
            state
                .column_order
                .iter()
                .position(|saved| saved == name)
                .unwrap_or(usize::MAX)
        });
        self.selected = snapshot
            .selected
            .iter()
            .filter_map(|id| self.keys.get_index_of(id))
            .collect();
        self.apply_order();
        Ok(())
    }
}

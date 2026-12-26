use super::{DomGrid, Item};
use ui_grid_core::{
    constants::SortDirection,
    filtering::prepare_grid_column_filters,
    pagination::{get_effective_page_size, get_first_row_index_value},
    row_searcher::run_value_filter,
    row_sorter::{SortKind, compare_values, sort_kind_for_values},
};
use ui_grid_core::{
    models::DisplayItem, pagination::get_current_page_value,
    pipeline::build_grid_pipeline_from_rows,
};

// Keep physical scroll geometry below Chrome's layout limit. Only compress
// the spacers, leaving all mounted rows at their requested pixel heights.
const MAX_SCROLL_HEIGHT: usize = 32_000_000;

fn scroll_range(total: usize, height: usize, scroll: usize) -> (usize, usize, usize) {
    let extent = total.min(MAX_SCROLL_HEIGHT);
    let max = extent.saturating_sub(height);
    let physical = scroll.min(max);
    let logical = if extent == total || max == 0 {
        physical
    } else {
        ((physical as u64 * (total - height) as u64) / max as u64) as usize
    };
    (logical, logical - physical, extent)
}

impl DomGrid {
    // Keep scalar records resident. Reordering a flat view only moves indices.
    fn flat_view(&mut self) {
        let ctx = &mut self.ctx;

        let filters = prepare_grid_column_filters(&ctx.columns, &ctx.active_filters);
        if ctx.sort_state.column_name.is_none()
            && filters.is_empty()
            && ctx.page_size == 0
            && ctx.options.total_items.is_none()
        {
            self.total = self.keys.len();
            ctx.current_page = 1;
            self.items.clear();
            self.items.extend((0..self.total).map(Item::Row));
            return;
        }
        let mut indices = (0..self.keys.len()).collect::<Vec<_>>();
        if ctx.options.enable_filtering && !filters.is_empty() {
            for spec in filters {
                let values = &self.values[&spec.column.name];
                indices.retain(|&i| {
                    spec.filters.iter().all(|filter| {
                        run_value_filter(values.get(i).unwrap_or(&serde_json::Value::Null), filter)
                    })
                });
            }
        }
        self.total = ctx.options.total_items.unwrap_or(indices.len());
        if let Some(name) = &ctx.sort_state.column_name
            && let Some(column) = ctx.columns.iter().find(|c| &c.name == name)
        {
            let values = &self.values[name];
            let cell = |i: usize| values.get(i).unwrap_or(&serde_json::Value::Null);
            let kind = sort_kind_for_values(column, || {
                indices
                    .iter()
                    .map(|&i| cell(i))
                    .find(|v| !v.is_null())
                    .cloned()
            });
            let desc = ctx.sort_state.direction == SortDirection::Desc;
            // Avoid repeated JSON decoding in the comparator. Skip allocation
            // on small or highly selective views. Non-finite inputs are rejected
            // at the boundary, so infinity can stand for missing values.
            if kind == SortKind::Number
                && indices.len() >= 4096
                && indices.len() >= values.len() / 4
            {
                let keys = values
                    .iter()
                    .map(|v| {
                        if v.is_null() {
                            f64::INFINITY
                        } else {
                            v.as_f64().unwrap_or_default()
                        }
                    })
                    .collect::<Vec<_>>();
                let key = |i: usize| keys.get(i).copied().unwrap_or(f64::INFINITY);
                indices.sort_by(|&a, &b| {
                    let order = key(a).partial_cmp(&key(b)).unwrap();
                    if desc { order.reverse() } else { order }
                });
            } else {
                indices.sort_by(|&a, &b| {
                    let order = compare_values(kind, cell(a), cell(b));
                    if desc { order.reverse() } else { order }
                });
            }
        }
        ctx.current_page =
            get_current_page_value(&ctx.options, ctx.current_page, self.total, ctx.page_size);
        if ctx.options.use_external_pagination {
            self.items.clear();
            self.items.extend(indices.into_iter().map(Item::Row));
            return;
        }
        let start =
            get_first_row_index_value(&ctx.options, ctx.current_page, self.total, ctx.page_size);
        let size = get_effective_page_size(&ctx.options, ctx.page_size, self.total);
        self.items.clear();
        self.items
            .extend(indices.into_iter().skip(start).take(size).map(Item::Row));
    }

    pub(super) fn refresh(&mut self) {
        if !self.dirty {
            return;
        }
        self.dirty = false;
        self.branch_nodes = self.parents.values().copied().collect();
        self.ctx.options.enable_tree_view = !self.parents.is_empty();
        if !self.structured() {
            self.page_positions.clear();
            self.flat_view();
            return;
        }
        let mut rows = (0..self.keys.len())
            .map(|i| self.materialize_row(i))
            .collect::<Vec<_>>();
        for &parent in self.parents.values() {
            rows[parent].has_children = true;
        }
        let persistent = if self.filtering() && !self.parents.is_empty() {
            let effective = self
                .parents
                .values()
                .map(|&i| {
                    let key = &self.keys[i];
                    (key.clone(), self.expanded(key))
                })
                .collect();
            Some(std::mem::replace(
                &mut self.ctx.expanded_tree_rows,
                effective,
            ))
        } else {
            None
        };
        let result = build_grid_pipeline_from_rows(&self.ctx, rows);
        if let Some(previous) = persistent {
            self.ctx.expanded_tree_rows = previous;
        }
        self.total = result.total_items;
        self.ctx.current_page = get_current_page_value(
            &self.ctx.options,
            self.ctx.current_page,
            self.total,
            self.ctx.page_size,
        );
        self.page_positions.resize(self.keys.len(), 0);
        for (position, row) in result.visible_rows.iter().enumerate() {
            self.page_positions[row.index] = position;
        }
        self.items = result
            .display_items
            .into_iter()
            .map(|item| match item {
                DisplayItem::Row(item) => Item::Row(item.row.index),
                DisplayItem::Group(g) => Item::Group(g.id, g.label, g.count, g.collapsed),
                DisplayItem::Expandable(e) => Item::Detail(e.row.index),
            })
            .collect();
    }
}

impl DomGrid {
    pub(super) fn visible_window(&mut self) -> (usize, usize, usize, usize) {
        let count = self.items.len();
        let size = self.ctx.row_size;
        if !self.ctx.options.enable_virtualization {
            return (0, count, 0, 0);
        }
        if self.ctx.expanded_rows.is_empty() {
            let (top, shift, extent) =
                scroll_range(count.saturating_mul(size), self.height, self.scroll);
            let range = ui_grid_virtualization::calculate_virtual_window(
                &ui_grid_virtualization::VirtualWindowRequest {
                    item_count: count,
                    item_size: size,
                    viewport_height: self.height + top % size,
                    overscan: 4,
                    scroll_top: top,
                },
            )
            .visible_range;
            let before = range.start.saturating_mul(size).saturating_sub(shift);
            return (
                range.start,
                range.end,
                before,
                extent.saturating_sub(before + (range.end - range.start) * size),
            );
        }
        if self.layout_dirty {
            self.offsets.clear();
            self.offsets.push(0);
            let mut height = 0usize;
            for item in &self.items {
                let h = match item {
                    Item::Detail(i) => self
                        .ctx
                        .options
                        .expandable_row_height
                        .unwrap_or(150)
                        .max(self.measured.get(i).copied().unwrap_or(0)),
                    _ => size,
                };
                height = height.saturating_add(h);
                self.offsets.push(height);
            }
            self.layout_dirty = false;
        }
        let total = self.offsets[count];
        let (top, shift, extent) = scroll_range(total, self.height, self.scroll);
        let start = self
            .offsets
            .partition_point(|&y| y <= top)
            .saturating_sub(5);
        let end = (self
            .offsets
            .partition_point(|&y| y < top.saturating_add(self.height))
            + 4)
        .min(count);
        let before = self.offsets[start].saturating_sub(shift);
        let mounted = self.offsets[end] - self.offsets[start];
        (start, end, before, extent.saturating_sub(before + mounted))
    }
}

impl DomGrid {
    pub(super) fn navigate(
        &mut self,
        key: &str,
        field: &str,
        arrow: &str,
    ) -> Result<(), &'static str> {
        let i = self.lookup(key)?;
        let col = self.column(field)?;
        self.refresh();
        let Some(position) = self
            .items
            .iter()
            .position(|item| matches!(item,Item::Row(row) if *row==i))
        else {
            return Ok(());
        };
        let last = self.ctx.columns.len() - 1;
        let (step, dest) = match arrow {
            "ArrowLeft" if col > 0 => (0, col - 1),
            "ArrowRight" if col < last => (0, col + 1),
            "ArrowLeft" => (-1, last),
            "ArrowRight" => (1, 0),
            "ArrowUp" => (-1, col),
            "ArrowDown" => (1, col),
            _ => return Err("unexpected navigation key"),
        };
        let mut cursor = position;
        while let Some(next) = cursor.checked_add_signed(step) {
            cursor = next;
            match self.items.get(next) {
                Some(Item::Row(r)) => {
                    self.focus = Some((*r, self.ctx.columns[dest].name.clone()));
                    break;
                }
                None => break,
                _ => continue,
            }
        }
        Ok(())
    }
}

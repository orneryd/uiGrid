use super::{DomGrid, Item, valid};
use std::collections::HashSet;
use ui_grid_core::{
    export::{GridExporterColumnType, GridExporterOptions, build_grid_csv},
    importer::{build_grid_importer_objects_from_csv, parse_grid_importer_csv},
    infinite_scroll::{
        InfiniteScrollRequest, MaybeRequestInfiniteScrollDataContext,
        maybe_request_infinite_scroll_data,
    },
    models::GridColumnType,
};

impl DomGrid {
    pub(super) fn csv(&mut self) -> String {
        self.refresh();
        let rows = self
            .items
            .iter()
            .filter_map(|item| match item {
                Item::Row(i) if !self.export_selected || self.selected.contains(i) => {
                    let mut row = self.materialize_row(*i);
                    // JS supplies numbers as f64. Use the same spelling as the
                    // visible cells for integral values in the CSV formatter.
                    if let Some(fields) = row.entity.as_object_mut() {
                        for value in fields.values_mut() {
                            if let Some(n) = value.as_f64().filter(|n| n.fract() == 0.) {
                                *value = serde_json::Value::String(n.to_string());
                            }
                        }
                    }
                    Some(row)
                }
                _ => None,
            })
            .collect::<Vec<_>>();
        let options = GridExporterOptions {
            csv_column_separator: self.separator.clone(),
            suppress_columns: Some(self.suppressed.iter().cloned().collect()),
            ..Default::default()
        };
        build_grid_csv(
            &self.ctx.columns,
            &rows,
            &options,
            GridExporterColumnType::Visible,
        )
    }

    // Validate the entire file before appending. Keys are supplied in a
    // dedicated CSV field so importing never rewrites existing records.
    pub(super) fn import_csv(&mut self, key_field: &str, source: &str) -> Result<(), &'static str> {
        if !self.pending.is_empty() || self.ctx.columns.is_empty() {
            return Err("declare columns and complete any pending row before import");
        }
        let raw =
            parse_grid_importer_csv(source.trim_start_matches('\u{feff}')).ok_or("empty CSV")?;
        let key = raw[0]
            .iter()
            .position(|v| v == key_field)
            .ok_or("missing key column")?;
        let mut seen = HashSet::new();
        for record in &raw[1..] {
            if record.len() != raw[0].len() {
                return Err("wrong column count");
            }
            let id = record[key].as_str();
            if !valid(id) || self.keys.contains(id) || !seen.insert(id) {
                return Err("invalid or duplicate row key");
            }
        }
        let mut rows = build_grid_importer_objects_from_csv(&raw, Some(&self.ctx.columns))
            .ok_or("invalid CSV")?;
        if rows
            .iter()
            .any(|row| row.as_object().is_none_or(|fields| fields.is_empty()))
        {
            return Err("no matching columns");
        }
        for column in &self.ctx.columns {
            if !matches!(
                column.r#type,
                GridColumnType::Number | GridColumnType::Boolean
            ) {
                continue;
            }
            for row in &mut rows {
                let Some(value) = row.get_mut(&column.name) else {
                    continue;
                };
                let text = value.as_str().unwrap_or_default().trim();
                *value = if text.is_empty() {
                    serde_json::Value::Null
                } else if column.r#type == GridColumnType::Number {
                    let n = text
                        .parse::<f64>()
                        .ok()
                        .and_then(serde_json::Number::from_f64)
                        .ok_or("invalid numeric cell")?;
                    serde_json::Value::Number(n)
                } else {
                    serde_json::Value::Bool(text.parse().map_err(|_| "invalid boolean cell")?)
                };
            }
        }
        for (raw, row) in raw[1..].iter().zip(rows) {
            let i = self.keys.len();
            self.keys.insert(raw[key].clone());
            for (name, values) in &mut self.values {
                values.resize(i, serde_json::Value::Null);
                values.push(row[name.as_str()].clone());
            }
        }
        Ok(())
    }

    pub(super) fn load_request(&mut self) -> &'static str {
        if !self.scrolled {
            return "";
        }
        self.scrolled = false;
        let state = &self.infinite;
        if !state.scroll_down && !state.scroll_up {
            return "";
        }
        // Use the same logical scroll transform and measured offsets as
        // virtualization, excluding overscan from the trigger threshold.
        let count = self.items.len();
        let size = self.ctx.row_size;
        let (first, viewport) = if !self.ctx.options.enable_virtualization {
            (0, count)
        } else if self.ctx.expanded_rows.is_empty() {
            let (top, _, _) =
                super::view::scroll_range(count.saturating_mul(size), self.height, self.scroll);
            (top / size, (self.height + top % size).div_ceil(size))
        } else {
            let (top, _, _) =
                super::view::scroll_range(self.offsets[count], self.height, self.scroll);
            let first = self
                .offsets
                .partition_point(|&y| y <= top)
                .saturating_sub(1);
            let end = self
                .offsets
                .partition_point(|&y| y < top.saturating_add(self.height))
                .min(count);
            (first, end.saturating_sub(first))
        };
        let request = maybe_request_infinite_scroll_data(&MaybeRequestInfiniteScrollDataContext {
            state: state.clone(),
            start_index: first,
            visible_rows: count,
            viewport_rows: viewport,
            threshold: self.threshold,
        });
        self.infinite = request.next_state;
        match request.request {
            Some(InfiniteScrollRequest::Top) => "up",
            Some(InfiniteScrollRequest::Bottom) => "down",
            None => "",
        }
    }
}

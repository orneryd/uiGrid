use super::{DomGrid, Item};
use std::fmt::Write;
use ui_grid_core::{
    export::header_label,
    utils::stringify_cell_value,
    viewmodel::{
        grid_expand_toggle_label, grid_group_disclosure_label, grid_grouping_button_label,
        grid_sort_aria_sort, grid_tree_toggle_label,
    },
};

fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
    out
}
pub(super) fn width(c: &ui_grid_core::models::GridColumnDef) -> usize {
    c.width
        .as_deref()
        .and_then(|s| s.parse().ok())
        .unwrap_or(176)
}

pub(super) struct Header {
    rules: String,
    headers: String,
    names: Vec<String>,
}
impl DomGrid {
    fn build_header(&self) -> Header {
        let labels = &self.ctx.options.labels;
        let size = self.ctx.row_size;
        let detail_height = self.ctx.options.expandable_row_height.unwrap_or(150);
        let mut rules = String::from(include_str!("grid.css"));
        write!(
            rules,
            concat!(
                ":host{{--ui-grid-row-height:{}px;--ui-grid-detail-height:{}px}}",
                ".line{{grid-template-columns:"
            ),
            size, detail_height
        )
        .unwrap();
        for c in &self.ctx.columns {
            write!(rules, " {}px", width(c)).unwrap();
        }
        rules.push('}');
        let mut headers = String::new();
        let mut left = 0;
        let mut right = self
            .ctx
            .columns
            .iter()
            .filter(|c| c.pinned_right)
            .map(width)
            .sum::<usize>();
        let names = self
            .ctx
            .columns
            .iter()
            .map(|c| escape(&c.name))
            .collect::<Vec<_>>();
        for (i, c) in self.ctx.columns.iter().enumerate() {
            let index = i + 1;
            if c.pinned_left {
                write!(
                    rules,
                    ".c{index}{{position:sticky;left:{left}px;z-index:1}}"
                )
                .unwrap();
                left += width(c);
            }
            if c.pinned_right {
                right -= width(c);
                write!(
                    rules,
                    ".c{index}{{position:sticky;right:{right}px;z-index:1}}"
                )
                .unwrap();
            }
            let label = escape(&header_label(c));
            let mut tools = String::new();
            if self.resizable(&c.name) {
                write!(tools,r#"<span class="resizer" part="resizer" role="separator" tabindex="0" aria-orientation="vertical" aria-label="{label}" aria-valuemin="88" aria-valuemax="10000" aria-valuenow="{}"></span>"#,width(c)).unwrap();
            }
            if self.parents.is_empty() {
                let grouped = self.ctx.group_by_columns.contains(&c.name);
                write!(tools,r#"<button type="button" data-action="group" aria-pressed="{grouped}" aria-label="{} {label}">&#8801;</button>"#,escape(&grid_grouping_button_label(grouped,labels))).unwrap();
            }
            if self.ctx.options.enable_filtering {
                let term = self
                    .ctx
                    .active_filters
                    .get(&c.name)
                    .map(String::as_str)
                    .unwrap_or("");
                write!(
                    tools,
                    include_str!("../templates/filter.fmt"),
                    column = names[i],
                    label = format_args!("{} {label}", escape(&labels.filter_column)),
                    term = escape(term)
                )
                .unwrap();
            }
            write!(
                headers,
                include_str!("../templates/header.fmt"),
                index = index,
                column = names[i],
                label = label,
                tools = tools,
                order = grid_sort_aria_sort(self.direction(&c.name))
            )
            .unwrap();
        }
        Header {
            rules,
            headers,
            names,
        }
    }

    pub(super) fn draw(&mut self) -> String {
        self.refresh();
        let count = self.items.len();
        let target = self.reveal_focus();
        let (start, end, before, after) = self.visible_window();
        if !self.paint && self.window == Some((start, end, before, after)) {
            return String::new();
        }
        self.window = Some((start, end, before, after));
        self.paint = false;
        let labels = &self.ctx.options.labels;
        if self.header_html.is_none() {
            self.header_html = Some(self.build_header());
        }
        let Header {
            rules,
            headers,
            names,
        } = self.header_html.as_ref().unwrap();
        let validators = self
            .ctx
            .columns
            .iter()
            .any(|c| c.validators.is_some())
            .then(|| ui_grid_core::validate::create_grid_validator_registry(labels));
        let mut rows = String::with_capacity(self.row_html.values().map(|(_, s)| s.len()).sum());
        if count == 0 {
            write!(
                rows,
                r#"<div role="row"><div role="gridcell"><slot name="empty">{}</slot></div></div>"#,
                escape(&labels.empty_heading)
            )
            .unwrap();
        }
        let focus = self.focus.as_ref().filter(|(row, _)| {
            self.items[start..end]
                .iter()
                .any(|item| matches!(item,Item::Row(r) if r==row))
        });
        // Reuse the shared portion of adjacent virtual windows only. Focus and
        // the first tabbable row can move even on a scroll with no data writes.
        let cache_rows = self.ctx.options.enable_virtualization && end - start <= 256;
        let mut next_cache =
            std::collections::HashMap::with_capacity(if cache_rows { end - start } else { 0 });
        let mut first_cell = true;
        for (offset, item) in self.items[start..end].iter().enumerate() {
            let position = start + offset + 2;
            match item {
                Item::Group(key, label, n, closed) => {
                    write!(
                        rows,
                        include_str!("../templates/group.fmt"),
                        key = escape(key),
                        position = position,
                        action = escape(&grid_group_disclosure_label(*closed, labels)),
                        open = !closed,
                        label = escape(label),
                        count = n
                    )
                    .unwrap();
                }
                Item::Detail(i) => {
                    write!(rows,r#"<div class="line detail" data-detail="{0}" role="row" aria-rowindex="{position}"><div role="gridcell"><slot name="expandable-row-{0}"></slot></div></div>"#,escape(&self.keys[*i])).unwrap();
                }
                Item::Row(r) => {
                    let default_tab = focus.is_none() && first_cell;
                    if cache_rows
                        && let Some((tab, html)) = self.row_html.remove(r)
                        && tab == default_tab
                    {
                        rows.push_str(&html);
                        next_cache.insert(*r, (tab, html));
                        first_cell = false;
                        continue;
                    }
                    let raw = &self.keys[*r];
                    let key = escape(raw);
                    let selected = self.selected.contains(r);
                    let mut cells = String::new();
                    for (i, c) in self.ctx.columns.iter().enumerate() {
                        let index = i + 1;
                        let column = &names[i];
                        let mut content = String::new();
                        if i == 0 {
                            if self.branch_nodes.contains(r) {
                                let open = self.expanded(raw);
                                write!(content,r#"<button type="button" data-action="tree" aria-expanded="{open}" aria-label="{}">{}</button>"#,escape(&grid_tree_toggle_label(open,labels)),if open{"&#8722;"}else{"+"}).unwrap();
                            }
                            if self.details {
                                let open = self.ctx.expanded_rows.get(raw) == Some(&true);
                                write!(content,r#"<button type="button" data-action="detail" aria-expanded="{open}" aria-label="{}">&#8597;</button>"#,escape(&grid_expand_toggle_label(open,labels))).unwrap();
                            }
                        }
                        let v = self.values[&c.name]
                            .get(*r)
                            .unwrap_or(&serde_json::Value::Null);
                        let value = if let Some(n) = v.as_f64().filter(|n| n.fract() == 0.0) {
                            n.to_string()
                        } else {
                            escape(&stringify_cell_value(v))
                        };
                        if self.projected.contains(&c.name) || self.templates.contains(&c.name) {
                            write!(
                                content,
                                r#"<slot data-cell="" name="cell-{}-{key}">{value}</slot>"#,
                                column.replace('%', "%25").replace('-', "%2D")
                            )
                            .unwrap();
                        } else if self.ctx.options.enable_cell_edit {
                            write!(
                                content,
                                include_str!("../templates/editor.fmt"),
                                value = value,
                                label = escape(&header_label(c))
                            )
                            .unwrap();
                        } else {
                            content.push_str(&value);
                        }
                        if let (Some(registry), Some(checks)) = (&validators, &c.validators) {
                            for (name, arg) in checks {
                                if !registry.run_validator(name, arg, v, v).unwrap_or(false) {
                                    write!(
                                        content,
                                        r#"<span role="alert">{}</span>"#,
                                        escape(&registry.get_message(name, arg))
                                    )
                                    .unwrap();
                                }
                            }
                        }
                        let focused = focus.is_some_and(|(row, col)| row == r && *col == c.name);
                        let tab = if focused || (focus.is_none() && first_cell) {
                            0
                        } else {
                            -1
                        };
                        first_cell = false;
                        write!(
                            cells,
                            include_str!("../templates/cell.fmt"),
                            index = index,
                            column = column,
                            focused = focused,
                            tab = tab,
                            state = if focused { "cell-focused" } else { "" },
                            content = content
                        )
                        .unwrap();
                    }
                    let html = format!(
                        include_str!("../templates/row.fmt"),
                        key = key,
                        page_index = self
                            .page_positions
                            .get(*r)
                            .copied()
                            .unwrap_or(start + offset),
                        selected = selected,
                        position = position,
                        cells = cells
                    );
                    rows.push_str(&html);
                    if cache_rows {
                        next_cache.insert(*r, (default_tab, html));
                    }
                }
            }
        }
        self.row_html = next_cache;
        let footer = if self.ctx.page_size == 0 {
            String::new()
        } else {
            format!(
                include_str!("../templates/pager.fmt"),
                previous = escape(&labels.pagination_previous),
                next = escape(&labels.pagination_next),
                page = format_args!(
                    "{} {} {} {}",
                    escape(&labels.pagination_page),
                    self.ctx.current_page,
                    escape(&labels.pagination_of),
                    self.pages()
                )
            )
        };
        format!(
            include_str!("../templates/frame.fmt"),
            target = target.map(|t| t.to_string()).unwrap_or_default(),
            rules = rules,
            spacers = format_args!(".before{{height:{before}px}}.after{{height:{after}px}}"),
            title = escape(self.ctx.options.title.as_deref().unwrap_or("UI Grid")),
            count = count.max(1) + 1,
            width = self.ctx.columns.len().max(1),
            headers = headers,
            rows = rows,
            footer = footer
        )
    }
}

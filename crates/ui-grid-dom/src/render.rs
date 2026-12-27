use super::{DomGrid, Item};
use std::fmt::Write;
use ui_grid_core::{
    constants::SortDirection,
    export::header_label,
    pagination::{get_first_row_index_value, get_last_row_index_value},
    utils::stringify_cell_value,
    viewmodel::{
        grid_expand_toggle_label, grid_group_disclosure_label, grid_grouping_button_label,
        grid_sort_aria_sort, grid_sort_button_label, grid_tree_toggle_label,
    },
};

fn disclosure(open: bool) -> &'static str {
    if open {
        "M7 10l5 5 5-5z"
    } else {
        "M10 7l5 5-5 5z"
    }
}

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

fn mark(checked: bool) -> &'static str {
    if checked {
        " ui-grid-selection-checkbox-checked"
    } else {
        ""
    }
}

pub(super) struct Header {
    checked: bool,
    rules: String,
    headers: String,
    filters: String,
    names: Vec<String>,
}
impl DomGrid {
    fn pinned_class(&self, i: usize) -> &'static str {
        let cols = &self.ctx.columns;
        if cols[i].pinned_left && !cols.get(i + 1).is_some_and(|c| c.pinned_left) {
            " is-pinned is-pinned-left-last"
        } else if cols[i].pinned_right && (i == 0 || !cols[i - 1].pinned_right) {
            " is-pinned is-pinned-right-first"
        } else if cols[i].pinned_left || cols[i].pinned_right {
            " is-pinned"
        } else {
            ""
        }
    }

    fn checkbox_pin(&self) -> &'static str {
        if self.ctx.columns.iter().any(|c| c.pinned_left) {
            " is-pinned"
        } else {
            ""
        }
    }

    fn build_header(&self, checked: bool) -> Header {
        let labels = &self.ctx.options.labels;
        let size = self.ctx.row_size;
        let detail_height = self.ctx.options.expandable_row_height.unwrap_or(150);
        let mut rules = String::from(include_str!("grid.css"));
        write!(
            rules,
            concat!(
                ":host{{--ui-grid-row-height:{}px;--ui-grid-detail-height:{}px}}",
                ".line,.line.ui-grid-data-row{{grid-template-columns:"
            ),
            size, detail_height
        )
        .unwrap();
        let offset = usize::from(self.checkbox_width != 0);
        if offset != 0 {
            write!(rules, " {}px", self.checkbox_width).unwrap();
        }
        for c in &self.ctx.columns {
            write!(rules, " {}px", width(c)).unwrap();
        }
        rules.push('}');
        for depth in 1..self.ctx.group_by_columns.len() {
            write!(
                rules,
                ".group-row.group-depth-{depth}{{padding-inline-start:{}px}}",
                10 + 20 * depth
            )
            .unwrap();
        }
        if !self.parents.is_empty() {
            for depth in 1..=self.parents.len().min(128) {
                write!(
                    rules,
                    ".tree-depth-{depth}>.cell-shell{{padding-inline-start:{}px}}",
                    10 * depth
                )
                .unwrap();
            }
        }
        let mut headers = String::new();
        let mut filters = String::new();
        let mut left = self.checkbox_width;
        if offset != 0 {
            let pin = self.checkbox_pin();
            write!(
                headers,
                include_str!("../templates/select-all.fmt"),
                pin = pin,
                checked = checked,
                mark = mark(checked)
            )
            .unwrap();
            if self.ctx.options.enable_filtering {
                write!(filters,r#"<div role="gridcell" aria-colindex="1" data-column="selectionRowHeaderCol" class="filter-cell ui-grid-selection-row-header{pin}"></div>"#).unwrap();
            }
        }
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
            let index = i + 1 + offset;
            if c.pinned_left {
                write!(
                    rules,
                    ".line .c{index}{{position:sticky;left:{left}px;z-index:1}}"
                )
                .unwrap();
                left += width(c);
            }
            if c.pinned_right {
                right -= width(c);
                write!(
                    rules,
                    ".line .c{index}{{position:sticky;right:{right}px;z-index:1}}"
                )
                .unwrap();
            }
            let label = escape(&header_label(c));
            let mut tools = String::new();
            if self.resizable(&c.name) {
                write!(tools,r#"<span class="column-resizer resizer" part="resizer" role="separator" tabindex="0" aria-orientation="vertical" aria-label="{label}" aria-valuemin="88" aria-valuemax="10000" aria-valuenow="{}"></span>"#,width(c)).unwrap();
            }
            if self.ctx.options.enable_grouping && self.parents.is_empty() {
                let grouped = self.ctx.group_by_columns.contains(&c.name);
                let active = if grouped { " chip-action-active" } else { "" };
                write!(tools,r#"<button class="chip-action{active}" type="button" data-action="group" aria-pressed="{grouped}" aria-label="{}"><svg class="control-icon" viewBox="0 0 24 24" aria-hidden="true" focusable="false"><path d="M4 6h8v4H4V6Zm0 8h8v4H4v-4Zm10-8h6v4h-6V6Zm0 8h6v4h-6v-4Z"></path></svg></button>"#,escape(&grid_grouping_button_label(grouped,labels))).unwrap();
            }
            let pin = self.pinned_class(i);
            if self.ctx.options.enable_pinning {
                let pinned = !pin.is_empty();
                write!(
                    tools,
                    include_str!("../templates/pin.fmt"),
                    active = if pinned { " chip-action-active" } else { "" },
                    action = if pinned { "unpin" } else { "pin-trigger" },
                    popup = if pinned { "false" } else { "menu" },
                    label = escape(if pinned {
                        &labels.unpin
                    } else {
                        &labels.pin_column
                    }),
                    left = escape(&labels.pin_left),
                    right = escape(&labels.pin_right),
                )
                .unwrap();
            }
            if self.ctx.options.enable_filtering {
                let term = self
                    .ctx
                    .active_filters
                    .get(&c.name)
                    .map(String::as_str)
                    .unwrap_or("");
                write!(
                    filters,
                    include_str!("../templates/filter.fmt"),
                    index = index,
                    pin = pin,
                    placeholder = escape(&labels.filter_placeholder),
                    column = names[i],
                    label = format_args!("{} {label}", escape(&labels.filter_placeholder)),
                    term = escape(term)
                )
                .unwrap();
            }
            let direction = self.direction(&c.name);
            write!(
                headers,
                include_str!("../templates/header.fmt"),
                index = index,
                column = names[i],
                label = label,
                tools = tools,
                order = grid_sort_aria_sort(direction),
                moving = self.ctx.options.enable_column_moving,
                active = format_args!(
                    "{}{}",
                    pin,
                    if direction == SortDirection::None {
                        ""
                    } else {
                        " is-active"
                    }
                ),
                sort = escape(&grid_sort_button_label(direction, labels)),
                path = match direction {
                    SortDirection::None => "M7 6h10v2H7V6Zm0 5h7v2H7v-2Zm0 5h4v2H7v-2Z",
                    SortDirection::Asc => "M12 5l-6 6h4v8h4v-8h4z",
                    SortDirection::Desc => "M12 19l6-6h-4V5h-4v8H6z",
                }
            )
            .unwrap();
        }
        if self.ctx.options.enable_filtering {
            filters = format!(
                r#"<div class="line filter-grid" role="row" aria-rowindex="2">{filters}</div>"#
            );
        }
        Header {
            checked,
            rules,
            headers,
            filters,
            names,
        }
    }

    pub(super) fn draw(&mut self) -> String {
        self.refresh();
        let count = self.items.len();
        let target = self.reveal_focus();
        let (start, end, before, after) = self.visible_window();
        let request = self.load_request();
        if request.is_empty() && !self.paint && self.window == Some((start, end, before, after)) {
            return String::new();
        }
        self.window = Some((start, end, before, after));
        let labels = &self.ctx.options.labels;
        let boxes = self.checkbox_width != 0;
        // Scrolling changes the mounted rows, never the page selection.
        // A grouped page can contain a million rows plus non-selectable items.
        let checked = boxes
            && if self.paint {
                self.all_checked()
            } else {
                self.header_html
                    .as_ref()
                    .is_some_and(|header| header.checked)
            };
        self.paint = false;
        let checkbox_pin = if boxes { self.checkbox_pin() } else { "" };
        if self
            .header_html
            .as_ref()
            .is_none_or(|h| h.checked != checked)
        {
            self.header_html = Some(self.build_header(checked));
        }
        let Header {
            checked: _,
            rules,
            headers,
            filters,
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
                r#"<div class="empty-state"><slot name="empty"><strong>{}</strong><p>{}</p></slot></div>"#,
                escape(&labels.empty_heading), escape(&labels.empty_description)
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
            let position = start + offset + 2 + usize::from(self.ctx.options.enable_filtering);
            match item {
                Item::Group(key, field, label, n, closed, depth) => {
                    let column = self
                        .ctx
                        .columns
                        .iter()
                        .find(|c| c.name == *field)
                        .map(header_label)
                        .unwrap_or_else(|| field.clone());
                    let suffix = match (*n, labels.group_rows_suffix.as_str()) {
                        (1, "rows") => "row",
                        (1, "lignes") => "ligne",
                        (1, "Zeilen") => "Zeile",
                        (1, "filas") => "fila",
                        (_, s) => s,
                    };
                    write!(
                        rows,
                        include_str!("../templates/group.fmt"),
                        depth = depth,
                        key = escape(key),
                        position = position,
                        action = escape(&grid_group_disclosure_label(*closed, labels)),
                        open = !closed,
                        label = escape(label),
                        column = escape(&column),
                        path = disclosure(!closed),
                        suffix = escape(suffix),
                        count = n
                    )
                    .unwrap();
                }
                Item::Detail(i) => {
                    let label = self
                        .values
                        .get("name")
                        .and_then(|col| col.get(*i))
                        .filter(|v| !v.is_null())
                        .map(stringify_cell_value);
                    let key = &self.keys[*i];
                    write!(rows,r#"<div class="line detail expandable-row" part="expandable-row" data-detail="{0}" role="row" aria-rowindex="{position}"><div role="gridcell" aria-colindex="1" aria-colspan="{1}"><slot name="expandable-row-{0}"><p>{2}</p></slot></div></div>"#,escape(key),names.len()+usize::from(boxes),escape(label.as_deref().unwrap_or(key))).unwrap();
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
                    let mut indent = String::new();
                    if !self.parents.is_empty() {
                        let mut node = r;
                        let mut depth = 0;
                        while let Some(parent) = self.parents.get(node) {
                            depth += 1;
                            node = parent;
                        }
                        if depth != 0 {
                            write!(indent, " tree-depth-{depth}").unwrap();
                        }
                    }
                    let odd = if (start + offset) % 2 != 0 {
                        " body-cell-odd"
                    } else {
                        ""
                    };
                    let selection = if selected {
                        " ui-grid-row-selected"
                    } else {
                        ""
                    };
                    let row_focus = if self.row_focus == Some(*r) {
                        " ui-grid-row-focused"
                    } else {
                        ""
                    };
                    let status = self.row_state.get(r).copied().unwrap_or("");
                    if boxes {
                        let focused =
                            focus.is_some_and(|(row, col)| row == r && col == super::CHECKBOX);
                        write!(
                            cells,
                            include_str!("../templates/checkbox.fmt"),
                            state = format_args!(
                                "{status}{odd}{selection}{row_focus}{}{}",
                                checkbox_pin,
                                if focused { " cell-focused" } else { "" }
                            ),
                            checked = selected,
                            mark = mark(selected),
                            focused = focused,
                            tab = if focused || default_tab { 0 } else { -1 }
                        )
                        .unwrap();
                        first_cell = false;
                    }
                    for (i, c) in self.ctx.columns.iter().enumerate() {
                        let index = i + 1 + usize::from(boxes);
                        let column = &names[i];
                        let mut controls = String::new();
                        if i == 0 {
                            if self.branch_nodes.contains(r) {
                                let open = self.expanded(raw);
                                write!(controls,r#"<button type="button" class="row-toggle" data-action="tree" aria-expanded="{open}" aria-label="{}"><svg class="toggle-icon" viewBox="0 0 24 24" aria-hidden="true"><path d="{}"></path></svg></button>"#,escape(&grid_tree_toggle_label(open,labels)),disclosure(open)).unwrap();
                            }
                            if self.details {
                                let open = self.ctx.expanded_rows.get(raw) == Some(&true);
                                write!(controls,r#"<button type="button" class="row-toggle" data-action="detail" aria-expanded="{open}" aria-label="{}"><svg class="toggle-icon" viewBox="0 0 24 24" aria-hidden="true"><path d="{}"></path></svg></button>"#,escape(&grid_expand_toggle_label(open,labels)),disclosure(open)).unwrap();
                            }
                        }
                        let mut content = String::new();
                        let v = self.values[&c.name]
                            .get(*r)
                            .unwrap_or(&serde_json::Value::Null);
                        let value = if let Some(n) = v.as_f64().filter(|n| n.fract() == 0.0) {
                            n.to_string()
                        } else {
                            escape(&stringify_cell_value(v))
                        };
                        let projected =
                            self.projected.contains(&c.name) || self.templates.contains(&c.name);
                        let editing = self
                            .editing
                            .as_ref()
                            .is_some_and(|(row, col)| row == r && *col == c.name);
                        if projected {
                            write!(
                                content,
                                r#"<slot data-cell="" name="cell-{}-{key}">{value}</slot>"#,
                                column.replace('%', "%25").replace('-', "%2D")
                            )
                            .unwrap();
                        } else if editing {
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
                        let mut messages = String::new();
                        if let (Some(registry), Some(checks)) = (&validators, &c.validators) {
                            for (name, arg) in checks {
                                if !registry.run_validator(name, arg, v, v).unwrap_or(false) {
                                    if messages.is_empty() {
                                        messages = escape(&labels.validate_error);
                                    }
                                    let message = escape(&registry.get_message(name, arg));
                                    write!(messages, "\n{message}").unwrap();
                                    write!(
                                        content,
                                        r#"<span class="sr-only" role="alert">{message}</span>"#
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
                            title = messages,
                            index = index,
                            column = column,
                            focused = focused,
                            tab = tab,
                            state = format_args!(
                                "{status}{odd}{selection}{row_focus}{}{}{}{}{}",
                                if i == 0 { indent.as_str() } else { "" },
                                if messages.is_empty() {
                                    ""
                                } else {
                                    " ui-grid-cell-invalid"
                                },
                                if editing {
                                    " cell-editing"
                                } else if self.ctx.options.enable_cell_edit && !projected {
                                    " is-editable"
                                } else {
                                    ""
                                },
                                if focused { " cell-focused" } else { "" },
                                self.pinned_class(i)
                            ),
                            controls = controls,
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
            let ctx = &self.ctx;
            // External data is already sliced. The pager still describes
            // the logical range in the complete remote result.
            let (first, last) = if ctx.options.use_external_pagination {
                let start = ctx
                    .current_page
                    .saturating_sub(1)
                    .saturating_mul(ctx.page_size);
                (
                    start,
                    start
                        .saturating_add(ctx.page_size)
                        .min(self.total)
                        .saturating_sub(1),
                )
            } else {
                (
                    get_first_row_index_value(
                        &ctx.options,
                        ctx.current_page,
                        self.total,
                        ctx.page_size,
                    ),
                    get_last_row_index_value(
                        &ctx.options,
                        ctx.current_page,
                        self.total,
                        ctx.page_size,
                    ),
                )
            };
            let range = if self.total == 0 {
                "0 of 0".to_string()
            } else {
                format!("{}-{} of {}", first + 1, last + 1, self.total)
            };
            let mut select = format!(
                r#"<select class="page-size" data-action="pageSize" aria-label="{}">"#,
                escape(&labels.pagination_rows)
            );
            let mut sizes = vec![10, 25, 50, 100];
            if !sizes.contains(&ctx.page_size) {
                sizes.push(ctx.page_size);
                sizes.sort_unstable();
            }
            for size in sizes {
                let selected = if size == ctx.page_size {
                    " selected"
                } else {
                    ""
                };
                write!(
                    select,
                    r#"<option value="{size}"{selected}>{size}</option>"#
                )
                .unwrap();
            }
            select.push_str("</select>");
            format!(
                include_str!("../templates/pager.fmt"),
                select = select,
                range = range,
                back = ctx.current_page <= 1,
                forward = ctx.current_page >= self.pages(),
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
            mode = if boxes { " checkbox-mode" } else { "" },
            request = request,
            target = target.map(|t| t.to_string()).unwrap_or_default(),
            rules = rules,
            spacers = format_args!(".before{{height:{before}px}}.after{{height:{after}px}}"),
            title = escape(self.ctx.options.title.as_deref().unwrap_or("Data grid")),
            count = count + 1 + usize::from(self.ctx.options.enable_filtering),
            filters = filters,
            width = (self.ctx.columns.len() + usize::from(boxes)).max(1),
            headers = headers,
            rows = rows,
            footer = footer
        )
    }
}

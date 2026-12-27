mod components;
mod data;
mod render;
mod state;
#[cfg(test)]
mod tests;
mod view;

use serde_json::Value;
use std::collections::{HashMap, HashSet};
use ui_grid_core::{
    constants::SortDirection,
    edit::parse_grid_edited_value,
    models::GridInfiniteScrollState,
    models::{
        BuildGridPipelineContext, GridColumnDef, GridColumnType, GridOptions, GridRow, SortState,
    },
    pagination::get_total_pages_value,
};
use wasm_bindgen::prelude::*;

#[wasm_bindgen(typescript_custom_section)]
const SCALARS: &str = "export type Scalar = string | number | boolean | null;";

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(typescript_type = "Scalar")]
    pub type Scalar;
}

const CHECKBOX: &str = "selectionRowHeaderCol";

enum Item {
    Row(usize),
    Group(String, String, String, usize, bool, usize),
    Detail(usize),
}

#[wasm_bindgen]
pub struct DomGrid {
    ctx: BuildGridPipelineContext,
    saved: Option<state::Snapshot>,
    keys: indexmap::IndexSet<String>,
    values: indexmap::IndexMap<String, Vec<Value>>,
    pending: Vec<Value>,
    parents: HashMap<usize, usize>,
    branch_nodes: HashSet<usize>,
    details: bool,
    measured: HashMap<usize, usize>,
    offsets: Vec<usize>,
    layout_dirty: bool,
    column_order: Vec<String>,
    row_state: HashMap<usize, &'static str>,
    infinite: GridInfiniteScrollState,
    threshold: usize,
    scrolled: bool,
    export_selected: bool,
    separator: Option<String>,
    suppressed: HashSet<String>,
    checkbox_width: usize,
    row_focus: Option<usize>,
    selected: HashSet<usize>,
    anchor: Option<usize>,
    brush: Option<bool>,
    editing: Option<(usize, String)>,
    focus: Option<(usize, String)>,
    reveal: Option<usize>,
    resize: Option<(String, f64, Option<String>)>,
    fixed: HashSet<String>,
    projected: HashSet<String>,
    templates: HashSet<String>,
    transient: HashMap<String, bool>,
    items: Vec<Item>,
    row_html: HashMap<usize, (bool, String)>,
    header_html: Option<render::Header>,
    page_positions: Vec<usize>,
    total: usize,
    height: usize,
    scroll: usize,
    window: Option<(usize, usize, usize, usize)>,
    dirty: bool,
    paint: bool,
}

impl Default for DomGrid {
    fn default() -> Self {
        Self::new()
    }
}

#[wasm_bindgen]
impl DomGrid {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self {
            saved: None,
            ctx: BuildGridPipelineContext {
                options: GridOptions {
                    enable_filtering: true,
                    enable_grouping: true,
                    enable_expandable: true,
                    ..Default::default()
                },
                current_page: 1,
                row_size: 40,
                ..Default::default()
            },
            keys: Default::default(),
            values: Default::default(),
            pending: Vec::new(),
            parents: HashMap::new(),
            column_order: Vec::new(),
            row_state: HashMap::new(),
            infinite: Default::default(),
            threshold: 20,
            scrolled: false,
            export_selected: false,
            separator: None,
            suppressed: Default::default(),
            checkbox_width: 0,
            row_focus: None,
            selected: HashSet::new(),
            anchor: None,
            brush: None,
            editing: None,
            focus: None,
            reveal: None,
            resize: None,
            fixed: HashSet::new(),
            branch_nodes: HashSet::new(),
            details: false,
            measured: HashMap::new(),
            offsets: Vec::new(),
            layout_dirty: true,
            projected: HashSet::new(),
            templates: HashSet::new(),
            transient: HashMap::new(),
            items: Vec::new(),
            row_html: HashMap::new(),
            header_html: None,
            page_positions: Vec::new(),
            total: 0,
            height: 400,
            scroll: 0,
            window: None,
            dirty: true,
            paint: true,
        }
    }

    /// Apply one binding or interaction. Coalesce writes before render().
    pub fn set(&mut self, op: &str, key: &str, field: &str, value: &Scalar) -> Result<(), String> {
        let v = scalar(value)?;
        self.apply(op, key, field, v).map_err(str::to_owned)
    }

    /// Stream a row as its key followed by one scalar per column in definition order.
    /// No partial row is visible to render. Send clear to discard all rows.
    pub fn push(&mut self, value: &Scalar) -> Result<(), String> {
        match scalar(value) {
            Ok(v) => self.push_value(v).map_err(str::to_owned),
            Err(error) => {
                self.pending.clear();
                Err(error)
            }
        }
    }

    pub fn render(&mut self, top: f64, height: f64) -> Result<String, String> {
        if !top.is_finite() || !height.is_finite() || height < 0.0 {
            return Err("invalid viewport".into());
        }
        let next = top.clamp(0., u32::MAX as f64) as usize;
        self.scrolled = next != self.scroll;
        self.scroll = next;
        self.height = (height as usize).clamp(1, 100_000);
        Ok(self.draw())
    }

    #[wasm_bindgen(js_name=exportCsv)]
    pub fn export_csv(&mut self) -> String {
        self.csv()
    }
}

fn scalar(value: &Scalar) -> Result<Value, String> {
    let raw: &JsValue = value.as_ref();
    Ok(if raw.is_string() {
        Value::String(raw.as_string().unwrap())
    } else if let Some(n) = raw.as_f64().filter(|n| n.is_finite()) {
        Value::from(n)
    } else if raw.is_null() {
        Value::Null
    } else if let Some(b) = raw.as_bool() {
        Value::Bool(b)
    } else {
        return Err("expected a JSON primitive".into());
    })
}

fn text(v: &Value) -> Result<&str, &'static str> {
    v.as_str().ok_or("expected string")
}
fn number(v: &Value, max: usize) -> Result<usize, &'static str> {
    v.as_f64()
        .filter(|n| n.is_finite() && *n >= 0. && *n <= max as f64 && n.fract() == 0.)
        .map(|n| n as usize)
        .ok_or("integer out of range")
}
fn flag(v: &Value) -> Result<bool, &'static str> {
    v.as_bool().ok_or("expected boolean")
}
fn valid(s: &str) -> bool {
    !s.is_empty() && !s.chars().any(char::is_control)
}

impl DomGrid {
    fn materialize_row(&self, i: usize) -> GridRow {
        let mut row = GridRow::new(
            self.keys[i].clone(),
            Value::Object(
                self.values
                    .iter()
                    .filter_map(|(name, column)| column.get(i).map(|v| (name.clone(), v.clone())))
                    .collect(),
            ),
            i,
            self.ctx.row_size,
        );
        row.parent_id = self.parents.get(&i).map(|p| self.keys[*p].clone());
        row.expanded = self.ctx.expanded_rows.get(&row.id) == Some(&true);
        row
    }
    fn column(&self, name: &str) -> Result<usize, &'static str> {
        self.ctx
            .columns
            .iter()
            .position(|c| c.name == name)
            .ok_or("unknown column")
    }
    fn lookup(&self, key: &str) -> Result<usize, &'static str> {
        self.keys.get_index_of(key).ok_or("unknown row")
    }
    fn all_checked(&self) -> bool {
        if self.selected.is_empty() {
            return false;
        }
        if !self.structured() {
            return self.selected.len() == self.items.len();
        }
        self.items
            .iter()
            .all(|item| !matches!(item,Item::Row(i) if !self.selected.contains(i)))
    }

    fn pages(&self) -> usize {
        get_total_pages_value(&self.ctx.options, self.total, self.ctx.page_size)
    }
    fn push_value(&mut self, value: Value) -> Result<(), &'static str> {
        if self.pending.is_empty() && (self.values.is_empty() || !value.as_str().is_some_and(valid))
        {
            return Err("expected row key after defining columns");
        }
        self.pending.push(value);
        if self.pending.len() <= self.values.len() {
            return Ok(());
        }
        let mut record = self.pending.drain(..);
        let Some(Value::String(key)) = record.next() else {
            unreachable!()
        };
        let (i, inserted) = self.keys.insert_full(key);
        if !inserted {
            return Err("duplicate row key");
        }
        for (values, v) in self.values.values_mut().zip(record) {
            if values.len() < i {
                values.resize(i, Value::Null);
            }
            values.push(v);
        }
        self.inserted(i);
        self.paint = true;
        Ok(())
    }

    fn inserted(&mut self, i: usize) {
        if self.dirty {
            return;
        }
        if self.ctx.page_size == 0
            && self.ctx.options.total_items.is_none()
            && self.ctx.sort_state.column_name.is_none()
            && self.ctx.active_filters.is_empty()
            && !self.structured()
        {
            self.items.push(Item::Row(i));
            self.total += 1;
        } else {
            self.dirty = true;
            self.layout_dirty = true;
            self.row_html.clear();
        }
    }

    fn apply(&mut self, op: &str, key: &str, field: &str, v: Value) -> Result<(), &'static str> {
        if v.is_array() || v.is_object() {
            return Err("expected scalar");
        }
        let mut rebuild = true;
        match op {
            "csvSelected" => {
                self.export_selected = flag(&v)?;
                return Ok(());
            }
            "csvSeparator" => {
                let separator = text(&v)?;
                if separator.chars().count() != 1 || separator.contains(['"', '\r', '\n']) {
                    return Err("expected one CSV separator");
                }
                self.separator = Some(separator.to_owned());
                return Ok(());
            }
            "csvSuppress" => {
                self.column(field)?;
                if flag(&v)? {
                    self.suppressed.insert(field.into());
                } else {
                    self.suppressed.remove(field);
                }
                return Ok(());
            }
            "importCsv" => self.import_csv(field, text(&v)?)?,
            "infiniteUp" | "infiniteDown" | "loadThreshold" | "dataLoaded" => {
                match op {
                    "infiniteUp" => self.infinite.scroll_up = flag(&v)?,
                    "infiniteDown" => self.infinite.scroll_down = flag(&v)?,
                    "loadThreshold" => self.threshold = number(&v, 1_000_000)?,
                    _ => self.infinite.data_loading = false,
                }
                return Ok(());
            }
            "cancelRow" => {
                self.pending.clear();
                return Ok(());
            }
            "reserve" => {
                let count = number(&v, 1_000_000)?;
                let additional = count.saturating_sub(self.keys.len());
                self.keys
                    .try_reserve(additional)
                    .map_err(|_| "row capacity exceeded")?;
                self.items
                    .try_reserve(additional)
                    .map_err(|_| "view capacity exceeded")?;
                for column in self.values.values_mut() {
                    column
                        .try_reserve(count.saturating_sub(column.len()))
                        .map_err(|_| "column capacity exceeded")?;
                }
                return Ok(());
            }
            "save" => {
                self.save();
                return Ok(());
            }
            "restore" => {
                self.restore()?;
                self.anchor = None;
                self.brush = None;
                self.editing = None;
            }
            "locale" => {
                use ui_grid_core::i18n::{create_grid_i18n_service, get_grid_i18n_labels};
                self.ctx.options.labels =
                    get_grid_i18n_labels(&create_grid_i18n_service(), text(&v)?);
                rebuild = false;
            }
            "required" | "minLength" | "maxLength" => {
                let i = self.column(field)?;
                let arg = if op == "required" {
                    Value::Bool(flag(&v)?)
                } else {
                    Value::from(number(&v, 1_000_000)?)
                };
                self.ctx.columns[i]
                    .validators
                    .get_or_insert_with(Default::default)
                    .insert(op.into(), arg);
                rebuild = false;
            }
            "externalTotal" => {
                self.ctx.options.total_items = if v.is_null() {
                    None
                } else {
                    Some(number(&v, 1_000_000_000)?)
                };
                self.ctx.options.use_external_pagination = self.ctx.options.total_items.is_some();
            }
            "column" => {
                if !self.pending.is_empty() {
                    return Err("finish the pending row first");
                }
                if !valid(field) || (self.checkbox_width != 0 && field == CHECKBOX) {
                    return Err("invalid column");
                }
                let label = text(&v)?.to_owned();
                if let Ok(i) = self.column(field) {
                    self.ctx.columns[i].display_name = Some(label);
                } else {
                    self.values.insert(field.into(), Vec::new());
                    self.column_order.push(field.into());
                    self.ctx.columns.push(GridColumnDef {
                        name: field.into(),
                        display_name: Some(label),
                        ..Default::default()
                    });
                    if self.ctx.columns.iter().any(|c| c.pinned_right) {
                        self.apply_order();
                    }
                }
            }
            "type" => {
                let i = self.column(field)?;
                self.ctx.columns[i].r#type = match text(&v)? {
                    "number" => GridColumnType::Number,
                    "boolean" => GridColumnType::Boolean,
                    "date" => GridColumnType::Date,
                    "string" => GridColumnType::String,
                    _ => return Err("unsupported type"),
                };
            }
            "beginEdit" | "cancelEdit" => {
                let i = self.lookup(key)?;
                self.column(field)?;
                if op == "beginEdit" {
                    if !self.ctx.options.enable_cell_edit
                        || self.templates.contains(field)
                        || self.projected.contains(field)
                    {
                        return Err("editing disabled");
                    }
                    self.editing = Some((i, field.into()));
                    self.focus = self.editing.clone();
                } else if self
                    .editing
                    .as_ref()
                    .is_some_and(|(r, c)| *r == i && c == field)
                {
                    self.editing = None;
                }
                rebuild = false;
            }
            "cell" | "edit" => {
                let col = self.column(field)?;
                if !valid(key) {
                    return Err("invalid row key");
                }
                let value = if op == "edit" {
                    let i = self.lookup(key)?;
                    if !self.ctx.options.enable_cell_edit {
                        return Err("editing disabled");
                    }
                    parse_grid_edited_value(
                        &self.ctx.columns[col],
                        text(&v)?,
                        self.values[field].get(i).unwrap_or(&Value::Null),
                    )
                } else {
                    v
                };
                let (i, inserted) = match self.keys.get_index_of(key) {
                    Some(i) => (i, false),
                    None => self.keys.insert_full(key.to_owned()),
                };
                if op == "edit"
                    && self
                        .editing
                        .as_ref()
                        .is_some_and(|(r, c)| *r == i && c == field)
                {
                    self.editing = None;
                    self.row_html.remove(&i);
                    self.paint = true;
                }
                let values = self.values.get_mut(field).unwrap();
                if values.get(i) == Some(&value) {
                    self.paint |= op == "edit";
                    return Ok(());
                }
                if op == "edit" {
                    self.row_state.insert(i, " ui-grid-row-dirty");
                }
                if i >= values.len() {
                    values.resize(i, Value::Null);
                    values.push(value);
                } else {
                    values[i] = value;
                }
                if !inserted {
                    self.row_html.remove(&i);
                }
                rebuild = self.structured()
                    || self.ctx.sort_state.column_name.as_deref() == Some(field)
                    || self.ctx.active_filters.contains_key(field);
                if inserted {
                    self.inserted(i);
                }
                // A hidden value cannot change the frame unless it affects membership or order.
                if !inserted
                    && !self.paint
                    && !rebuild
                    && !self.dirty
                    && self.window.is_some_and(|(start, end, _, _)| {
                        !self.items[start..end]
                            .iter()
                            .any(|item| matches!(item, Item::Row(r) if *r==i))
                    })
                {
                    return Ok(());
                }
            }
            "clear" => {
                self.pending.clear();
                for values in self.values.values_mut() {
                    values.clear();
                }
                self.keys.clear();
                self.infinite.data_loading = false;
                self.row_state.clear();
                self.selected.clear();
                self.anchor = None;
                self.brush = None;
                self.editing = None;
                self.row_focus = None;
                self.focus = None;
                self.reveal = None;
                self.parents.clear();
                self.page_positions.clear();
                self.measured.clear();
                self.ctx.expanded_rows.clear();
                self.ctx.expanded_tree_rows.clear();
                self.transient.clear();
                self.ctx.collapsed_groups.clear();
                self.ctx.current_page = 1;
            }
            "parent" => {
                let child = self.lookup(key)?;
                if v.is_null() {
                    self.parents.remove(&child);
                } else {
                    let parent = self.lookup(text(&v)?)?;
                    let mut depth = 0;
                    let mut next = Some(parent);
                    while let Some(n) = next {
                        if n == child {
                            return Err("cyclic parent");
                        }
                        depth += 1;
                        next = self.parents.get(&n).copied();
                    }
                    if !self.ctx.group_by_columns.is_empty() {
                        return Err("ungroup before adding tree links");
                    }
                    // The shared tree traversal is recursive. Bound existing subtrees too.
                    if depth > 128 {
                        return Err("tree depth exceeds 128");
                    }
                    if self.parents.values().any(|&p| p == child) {
                        for &node in self.parents.keys() {
                            let mut current = node;
                            let mut levels = 0;
                            while let Some(&p) = self.parents.get(&current) {
                                levels += 1;
                                if p == child {
                                    if levels + depth > 128 {
                                        return Err("tree depth exceeds 128");
                                    }
                                    break;
                                }
                                current = p;
                            }
                        }
                    }
                    self.parents.insert(child, parent);
                }
            }
            "tree" => {
                let row = self.lookup(key)?;
                if !field.is_empty() {
                    self.column(field)?;
                    self.focus = Some((row, field.into()));
                }
                let next = !self.expanded(key);
                if self.filtering() {
                    self.transient.insert(key.into(), next);
                } else {
                    self.ctx.expanded_tree_rows.insert(key.into(), next);
                }
            }
            "filter" => {
                self.column(field)?;
                let term = text(&v)?;
                if term.trim().is_empty() {
                    self.ctx.active_filters.remove(field);
                } else {
                    self.ctx.active_filters.insert(field.into(), term.into());
                }
                self.transient.clear();
                self.ctx.current_page = 1;
            }
            "sort" => {
                self.column(field)?;
                let direction = match v.as_str() {
                    Some("asc") => SortDirection::Asc,
                    Some("desc") => SortDirection::Desc,
                    Some("none") => SortDirection::None,
                    None if v.is_null() => match self.direction(field) {
                        SortDirection::None => SortDirection::Asc,
                        SortDirection::Asc => SortDirection::Desc,
                        SortDirection::Desc => SortDirection::None,
                    },
                    _ => return Err("invalid sort direction"),
                };
                self.focus = None;
                self.ctx.sort_state = SortState {
                    column_name: (direction != SortDirection::None).then(|| field.into()),
                    direction,
                };
            }
            "group" => {
                if !self.ctx.options.enable_grouping {
                    return Err("grouping disabled");
                }
                self.column(field)?;
                if !self.parents.is_empty() {
                    return Err("tree and grouping are mutually exclusive");
                }
                if self.ctx.group_by_columns.iter().any(|n| n == field) {
                    self.ctx.group_by_columns.retain(|n| n != field)
                } else if self.ctx.group_by_columns.len() < 16 {
                    self.ctx.group_by_columns.push(field.into())
                } else {
                    return Err("too many group levels");
                }
            }
            "collapse" | "detail" => {
                if op == "detail" {
                    let row = self.lookup(key)?;
                    if !self.details {
                        return Err("details disabled");
                    }
                    if !field.is_empty() {
                        self.column(field)?;
                        self.focus = Some((row, field.into()));
                    }
                }
                let map = if op == "detail" {
                    &mut self.ctx.expanded_rows
                } else {
                    &mut self.ctx.collapsed_groups
                };
                if map.remove(key).is_none() {
                    map.insert(key.into(), true);
                }
            }
            "navigate" => {
                self.navigate(key, field, text(&v)?)?;
                rebuild = false;
            }
            "rowState" => {
                let i = self.lookup(key)?;
                match text(&v)? {
                    "clean" => self.row_state.remove(&i),
                    "dirty" => self.row_state.insert(i, " ui-grid-row-dirty"),
                    "saving" => self.row_state.insert(i, " ui-grid-row-saving"),
                    "error" => self.row_state.insert(i, " ui-grid-row-error"),
                    _ => return Err("invalid row state"),
                };
                self.row_html.remove(&i);
                self.paint = true;
                return Ok(());
            }
            "checkboxWidth" => {
                let width = number(&v, 4096)?;
                if width != 0 && (width < 16 || self.values.contains_key(CHECKBOX)) {
                    return Err("invalid checkbox column");
                }
                if width == 0 {
                    self.row_focus = None;
                    if self.focus.as_ref().is_some_and(|(_, col)| col == CHECKBOX) {
                        self.focus = None;
                    }
                }
                self.checkbox_width = width;
                rebuild = false;
            }
            "selectAll" | "toggleAll" => {
                self.refresh();
                let select = if op == "toggleAll" {
                    self.focus = None;
                    !self.all_checked()
                } else {
                    flag(&v)?
                };
                self.selected.clear();
                if select {
                    self.selected
                        .extend(self.items.iter().filter_map(|item| match item {
                            Item::Row(i) => Some(*i),
                            _ => None,
                        }));
                }
                self.anchor = None;
                self.brush = None;
                rebuild = false;
            }
            "selectRange" | "select"
                if self.checkbox_width != 0
                    && !field.is_empty()
                    && field != CHECKBOX
                    && v.is_null() =>
            {
                let i = self.lookup(key)?;
                self.column(field)?;
                self.row_focus = Some(i);
                self.focus = Some((i, field.into()));
                rebuild = false;
            }
            "selectRange" => {
                let i = self.lookup(key)?;
                let checkbox = self.checkbox_width != 0 && field == CHECKBOX;
                if !checkbox && !field.is_empty() {
                    self.column(field)?;
                }
                self.refresh();
                let position = |idx| {
                    self.items
                        .iter()
                        .position(|item| matches!(item, Item::Row(r) if *r == idx))
                };
                let end = position(i).ok_or("row outside page")?;
                let start = self.anchor.and_then(position).unwrap_or(end);
                for item in &self.items[start.min(end)..=start.max(end)] {
                    if let Item::Row(r) = item {
                        self.selected.insert(*r);
                    }
                }
                if checkbox {
                    self.row_focus = Some(i);
                }
                if !field.is_empty() {
                    self.focus = Some((i, field.into()));
                }
                self.anchor = Some(i);
                rebuild = false;
            }
            "select" | "paint" | "checkKey" => {
                let i = self.lookup(key)?;
                let checkbox = self.checkbox_width != 0 && field == CHECKBOX;
                if !checkbox && !field.is_empty() {
                    self.column(field)?;
                }
                if op == "checkKey" && !checkbox {
                    return Err("expected checkbox");
                }
                let selected = if op == "paint" {
                    if flag(&v)? {
                        self.brush = Some(!self.selected.contains(&i));
                    }
                    self.brush.ok_or("start a selection drag first")?
                } else if v.is_null() {
                    !self.selected.contains(&i)
                } else {
                    flag(&v)?
                };
                if checkbox && op != "checkKey" {
                    self.row_focus = Some(i);
                }
                if !field.is_empty() {
                    self.focus = Some((i, field.into()));
                }
                self.anchor = Some(i);
                if selected {
                    self.selected.insert(i);
                } else {
                    self.selected.remove(&i);
                }
                rebuild = false;
            }
            "pageSize" => {
                let size = number(&v, 1_000_000)?;
                self.ctx.page_size = size;
                self.ctx.options.enable_pagination = size != 0;
                self.ctx.current_page = 1;
            }
            "page" => self.ctx.current_page = number(&v, 1_000_000)?.max(1),
            "previous" => self.ctx.current_page = self.ctx.current_page.saturating_sub(1).max(1),
            "next" => self.ctx.current_page = self.ctx.current_page.saturating_add(1),
            "template" => {
                if !valid(field) || (self.checkbox_width != 0 && field == CHECKBOX) {
                    return Err("invalid template field");
                }
                if flag(&v)? {
                    self.templates.insert(field.into());
                } else {
                    self.templates.remove(field);
                }
                rebuild = false;
            }
            "slot" => {
                self.column(field)?;
                if flag(&v)? {
                    self.projected.insert(field.into());
                } else {
                    self.projected.remove(field);
                }
                rebuild = false;
            }
            "resizing" => {
                self.ctx.options.enable_column_resizing = flag(&v)?;
                rebuild = false;
            }
            "resizable" => {
                self.column(field)?;
                if flag(&v)? {
                    self.fixed.remove(field);
                } else {
                    self.fixed.insert(field.into());
                }
                rebuild = false;
            }
            "resizeStart" | "resizeTo" | "resizeStop" | "resizeCancel" | "resizeKey" | "fit"
            | "fitMore" => {
                self.resize_column(op, field, &v)?;
                if op == "resizeStart" {
                    return Ok(());
                }
                rebuild = false;
            }
            "width" => {
                let i = self.column(field)?;
                self.ctx.columns[i].width = Some(number(&v, 10000)?.max(40).to_string());
                rebuild = false;
            }
            "pin" => {
                let i = self.column(field)?;
                let side = text(&v)?;
                if !matches!(side, "left" | "right" | "none") {
                    return Err("invalid pin");
                }
                self.ctx.columns[i].pinned_left = side == "left";
                self.ctx.columns[i].pinned_right = side == "right";
                self.apply_order();
                rebuild = false;
            }
            "moving" => {
                self.ctx.options.enable_column_moving = flag(&v)?;
                rebuild = false;
            }
            "pinning" => {
                self.ctx.options.enable_pinning = flag(&v)?;
                rebuild = false;
            }
            "move" | "drop" => {
                let i = self.column(field)?;
                let to = if op == "drop" {
                    if !self.ctx.options.enable_column_moving {
                        return Err("moving disabled");
                    }
                    self.column(text(&v)?)?
                } else {
                    number(&v, self.ctx.columns.len() - 1)?
                };
                let name = &self.ctx.columns[i].name;
                let pos = self
                    .column_order
                    .iter()
                    .position(|n| n == name)
                    .ok_or("unknown source")?;
                let target = &self.ctx.columns[to].name;
                let dest = self
                    .column_order
                    .iter()
                    .position(|n| n == target)
                    .ok_or("unknown target")?;
                let moved = self.column_order.remove(pos);
                self.column_order.insert(dest, moved);
                self.apply_order();
                rebuild = false;
            }
            "title" => {
                self.ctx.options.title = Some(text(&v)?.into());
                rebuild = false;
            }
            "detailHeight" => {
                self.ctx.options.expandable_row_height = Some(number(&v, 100_000)?.max(1));
                self.layout_dirty = true;
                rebuild = false;
            }
            "measure" => {
                let i = self.lookup(key)?;
                let h = number(&v, 1_000_000)?;
                if self.measured.insert(i, h) == Some(h) {
                    return Ok(());
                }
                self.layout_dirty = true;
                rebuild = false;
            }
            "details" => {
                self.details = flag(&v)?;
                if !self.details {
                    self.ctx.expanded_rows.clear();
                }
            }
            "editable" => {
                self.ctx.options.enable_cell_edit = flag(&v)?;
                if !self.ctx.options.enable_cell_edit {
                    self.editing = None;
                }
                rebuild = false;
            }
            "grouping" => {
                self.ctx.options.enable_grouping = flag(&v)?;
                if !self.ctx.options.enable_grouping {
                    self.ctx.group_by_columns.clear();
                    self.ctx.collapsed_groups.clear();
                }
            }
            "filtering" => {
                self.ctx.options.enable_filtering = flag(&v)?;
                self.transient.clear();
            }
            "virtual" => self.ctx.options.enable_virtualization = flag(&v)?,
            "rowHeight" => self.ctx.row_size = number(&v, 4096)?.max(24),
            _ => return Err("unknown operation"),
        }
        if !matches!(
            op,
            "cell"
                | "edit"
                | "measure"
                | "select"
                | "paint"
                | "checkKey"
                | "selectRange"
                | "selectAll"
                | "beginEdit"
                | "cancelEdit"
                | "navigate"
                | "tree"
                | "detail"
                | "page"
                | "previous"
                | "next"
        ) {
            self.header_html = None;
        }
        if rebuild || !matches!(op, "cell" | "edit" | "measure" | "detailHeight" | "title") {
            self.row_html.clear();
        }
        self.layout_dirty |= rebuild;
        self.dirty |= rebuild;
        self.paint = true;
        Ok(())
    }
    // Pinning temporarily partitions the user's chosen order. Keep data
    // ingestion order in values independent of both pinning and dragging.
    fn apply_order(&mut self) {
        let order = &self.column_order;
        self.ctx.columns.sort_by_cached_key(|c| {
            (
                !c.pinned_left,
                c.pinned_right,
                order
                    .iter()
                    .position(|name| name == &c.name)
                    .unwrap_or(usize::MAX),
            )
        });
    }
    fn direction(&self, field: &str) -> SortDirection {
        if self.ctx.sort_state.column_name.as_deref() == Some(field) {
            self.ctx.sort_state.direction
        } else {
            SortDirection::None
        }
    }
    fn filtering(&self) -> bool {
        self.ctx.options.enable_filtering && !self.ctx.active_filters.is_empty()
    }
    fn expanded(&self, key: &str) -> bool {
        if self.filtering() {
            self.transient.get(key).copied().unwrap_or(true)
        } else {
            self.ctx.expanded_tree_rows.get(key) == Some(&true)
        }
    }
    fn structured(&self) -> bool {
        !self.parents.is_empty()
            || !self.ctx.group_by_columns.is_empty()
            || !self.ctx.expanded_rows.is_empty()
    }
}

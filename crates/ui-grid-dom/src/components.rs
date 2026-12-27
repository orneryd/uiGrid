use super::{DomGrid, Scalar};
use wasm_bindgen::prelude::*;

// Each component has exactly one scalar action entry point. The receiver is
// the shared grid, so cells never own copies of records or pipeline state.
macro_rules! component {
    ($name:ident, $($action:literal)|+) => {
        #[wasm_bindgen]
        impl DomGrid {
            pub fn $name(&mut self, action: &str, row: &str, column: &str, value: &Scalar) -> Result<(), String> {
                match action {
                    $($action)|+ => self.set(action, row, column, value),
                    _ => Err(concat!("invalid ", stringify!($name), " action").into()),
                }
            }
        }
    };
}

component!(
    header,
    "checkboxWidth"
        | "toggleAll"
        | "sort"
        | "group"
        | "move"
        | "drop"
        | "moving"
        | "pinning"
        | "pin"
        | "width"
        | "resizing"
        | "resizable"
        | "resizeStart"
        | "resizeTo"
        | "resizeStop"
        | "resizeCancel"
        | "resizeKey"
        | "fit"
        | "fitMore"
        | "column"
        | "type"
);
component!(filter, "filter");
component!(cell, "cell" | "select" | "navigate");
component!(
    editor,
    "beginEdit" | "cancelEdit" | "edit" | "required" | "minLength" | "maxLength"
);
component!(
    row,
    "checkKey"
        | "rowState"
        | "paint"
        | "select"
        | "selectRange"
        | "selectAll"
        | "tree"
        | "parent"
        | "detail"
        | "measure"
);
component!(group, "collapse");
component!(
    pager,
    "infiniteUp"
        | "infiniteDown"
        | "loadThreshold"
        | "dataLoaded"
        | "page"
        | "pageSize"
        | "previous"
        | "next"
        | "externalTotal"
);
component!(template, "slot" | "template");

impl DomGrid {
    pub(super) fn resizable(&self, field: &str) -> bool {
        self.ctx.options.enable_column_resizing && !self.fixed.contains(field)
    }

    pub(super) fn resize_column(
        &mut self,
        op: &str,
        field: &str,
        v: &serde_json::Value,
    ) -> Result<(), &'static str> {
        let i = self.column(field)?;
        let width = super::render::width(&self.ctx.columns[i]) as f64;
        let coordinate = || {
            v.as_f64()
                .filter(|n| n.is_finite())
                .ok_or("expected pointer coordinate")
        };
        if op == "resizeCancel" {
            if let Some((name, _, original)) = self.resize.take() {
                let index = self.column(&name)?;
                self.ctx.columns[index].width = original;
            }
            return Ok(());
        }
        if !self.resizable(field) {
            return Err("column resizing disabled");
        }
        let next = match op {
            "resizeStart" => {
                self.resize = Some((
                    field.to_owned(),
                    coordinate()? - width,
                    self.ctx.columns[i].width.clone(),
                ));
                return Ok(());
            }
            "resizeTo" | "resizeStop" => {
                let (_, origin, _) = self
                    .resize
                    .as_ref()
                    .filter(|(name, _, _)| name == field)
                    .ok_or("no active resize")?;
                let result = coordinate()? - origin;
                if op == "resizeStop" {
                    self.resize = None;
                }
                result
            }
            "resizeKey" => match super::text(v)? {
                "ArrowLeft" => width - 8.,
                "ArrowRight" => width + 8.,
                "Home" => 88.,
                "End" => 10000.,
                _ => return Err("unexpected resize key"),
            },
            "fit" => coordinate()? + 32.,
            "fitMore" => width.max(coordinate()? + 32.),
            _ => return Err("unexpected resize action"),
        };
        self.ctx.columns[i].width = Some((next.round().clamp(88., 10000.) as usize).to_string());
        Ok(())
    }
}

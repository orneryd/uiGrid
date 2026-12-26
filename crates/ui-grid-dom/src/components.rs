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
    "sort" | "group" | "move" | "pin" | "width" | "column" | "type"
);
component!(filter, "filter");
component!(cell, "cell" | "select" | "navigate");
component!(editor, "edit" | "required" | "minLength" | "maxLength");
component!(row, "select" | "tree" | "parent" | "detail" | "measure");
component!(group, "collapse");
component!(
    pager,
    "page" | "pageSize" | "previous" | "next" | "externalTotal"
);
component!(template, "slot" | "template");

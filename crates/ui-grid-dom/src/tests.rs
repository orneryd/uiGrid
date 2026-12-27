use super::{DomGrid, Item};
use serde_json::{Value, json};

fn grid(count: usize) -> DomGrid {
    let mut g = DomGrid::new();
    g.apply("column", "", "score", json!("Score")).unwrap();
    for i in 0..count {
        g.apply("cell", &i.to_string(), "score", json!(i)).unwrap();
    }
    g
}
fn indices(g: &mut DomGrid) -> Vec<usize> {
    g.refresh();
    g.items
        .iter()
        .filter_map(|item| {
            if let Item::Row(i) = item {
                Some(*i)
            } else {
                None
            }
        })
        .collect()
}

#[test]
fn group_collapse_round_trips_and_projection_uses_page_indices() {
    let mut g = grid(4);
    g.apply("group", "", "score", Value::Null).unwrap();
    g.apply("sort", "", "score", json!("desc")).unwrap();
    let first = g.draw();
    assert!(first.contains(r#"data-row="3" data-row-index="0""#));
    let Item::Group(key, ..) = &g.items[0] else {
        panic!("expected a group");
    };
    assert_eq!(key, "score:3");
    let key = key.clone();
    g.apply("collapse", &key, "", Value::Null).unwrap();
    let collapsed = g.draw();
    assert!(!collapsed.contains(r#"data-row="3" data-row-index"#));
    assert!(collapsed.contains(r#"data-row="2" data-row-index="1""#));
    g.apply("save", "", "", Value::Null).unwrap();
    g.apply("collapse", &key, "", Value::Null).unwrap();
    assert_eq!(g.draw(), first);
    g.apply("restore", "", "", Value::Null).unwrap();
    assert_eq!(g.draw(), collapsed);
    g.apply("group", "", "score", Value::Null).unwrap();
    g.apply("sort", "", "score", json!("asc")).unwrap();
    assert!(g.draw().contains(r#"data-row="3" data-row-index="3""#));
}
#[test]
fn memoized_rows_match_cold_frames_and_reveal_hidden_edits() {
    let mut g = grid(200);
    g.apply("reserve", "", "", json!(300)).unwrap();
    for top in [0., 40., 400., 200., 0.] {
        let html = g.render(top, 400.).unwrap();
        assert_eq!(html.matches(r#"tabindex="0" data-focused"#).count(), 1);
        assert!(g.row_html.len() <= 18);
        g.row_html.clear();
        g.paint = true;
        assert_eq!(html, g.render(top, 400.).unwrap());
    }
    g.apply("cell", "199", "score", json!(220)).unwrap();
    assert!(g.render(0., 400.).unwrap().is_empty());
    g.apply("sort", "", "score", json!("desc")).unwrap();
    assert!(g.draw().contains("class=\"cell-content\">220</div>"));
    g.apply("cell", "0", "score", json!(300)).unwrap();
    assert!(g.draw().contains(r#"data-row="0" data-row-index="0""#));
    g.apply("filter", "", "score", json!("300")).unwrap();
    assert_eq!(indices(&mut g), vec![0]);
    g.draw();
    g.apply("cell", "100", "score", json!(300)).unwrap();
    assert!(g.draw().contains(r#"data-row="100""#));
    g.apply("clear", "", "", Value::Null).unwrap();
    g.draw();
    g.apply("sort", "", "score", json!("none")).unwrap();
    g.apply("filter", "", "score", json!("")).unwrap();
    g.draw();
    g.apply("cell", "new", "score", Value::Null).unwrap();
    assert!(g.draw().contains(r#"data-row="new""#));
}
#[test]
fn push_is_atomic_preserves_definition_order_and_rejects_duplicate_ids() {
    let mut g = grid(1);
    g.apply("column", "", "label", json!("Label")).unwrap();
    g.apply("move", "", "label", json!(0)).unwrap();
    g.push_value(json!("a")).unwrap();
    g.push_value(json!(14)).unwrap();
    assert_eq!(indices(&mut g), vec![0]);
    assert!(g.apply("column", "", "late", json!("Late")).is_err());
    g.push_value(json!(false)).unwrap();
    assert_eq!(indices(&mut g), vec![0, 1]);
    assert_eq!(g.values["label"], vec![Value::Null, json!(false)]);
    assert_eq!(g.values["score"][1], 14);
    for v in [json!("a"), json!(0)] {
        g.push_value(v).unwrap();
    }
    assert!(g.push_value(json!("wrong")).is_err());
    g.push_value(json!("b")).unwrap();
    g.apply("cancelRow", "", "", Value::Null).unwrap();
    assert!(g.push_value(Value::Null).is_err());
    assert_eq!(g.keys.len(), 2);
    assert_eq!(g.values["score"][1], 14);
}

#[test]
fn accelerated_numeric_order_matches_core_for_missing_mixed_and_equal_values() {
    use ui_grid_core::row_sorter::{SortKind, compare_values};
    let mut g = grid(0);
    g.apply("type", "", "score", json!("number")).unwrap();
    for i in 0..5000 {
        g.push_value(json!(i.to_string())).unwrap();
        g.push_value(match i % 8 {
            0 => Value::Null,
            1 => json!(true),
            2 => json!("2"),
            3 => json!(-0.0),
            4 => json!(-1.5),
            _ => json!(i % 7),
        })
        .unwrap();
    }
    g.apply("column", "", "extra", json!("Extra")).unwrap();
    g.apply("cell", "sparse", "extra", json!(0)).unwrap();
    for direction in ["asc", "desc"] {
        let mut expected = (0..g.keys.len()).collect::<Vec<_>>();
        let value = |i: usize| g.values["score"].get(i).unwrap_or(&Value::Null);
        expected.sort_by(|&a, &b| {
            let order = compare_values(SortKind::Number, value(a), value(b));
            if direction == "asc" {
                order
            } else {
                order.reverse()
            }
        });
        g.apply("sort", "", "score", json!(direction)).unwrap();
        assert_eq!(indices(&mut g), expected);
    }
}

#[test]
fn numeric_changes_update_the_order_without_cross_grid_state() {
    let mut a = grid(12);
    let mut b = grid(12);
    a.apply("sort", "", "score", json!("desc")).unwrap();
    assert_eq!(indices(&mut a)[0], 11);
    a.apply("cell", "2", "score", json!(13)).unwrap();
    assert_eq!(indices(&mut a)[0], 2);
    assert_eq!(indices(&mut b), (0..12).collect::<Vec<_>>());
    assert!(b.apply("cell", "0", "score", json!({"bad":true})).is_err());
    assert_eq!(b.values["score"][0], 0);
}
#[test]
fn retained_state_and_external_pages() {
    let mut g = grid(9);
    g.apply("pageSize", "", "", json!(3)).unwrap();
    g.apply("page", "", "", json!(2)).unwrap();
    g.apply("select", "4", "", json!(true)).unwrap();
    g.apply("save", "", "", Value::Null).unwrap();
    g.apply("filter", "", "score", json!("8")).unwrap();
    g.apply("select", "4", "", json!(false)).unwrap();
    assert_eq!(indices(&mut g), vec![8]);
    g.apply("restore", "", "", Value::Null).unwrap();
    assert_eq!(indices(&mut g), vec![3, 4, 5]);
    assert!(g.selected.contains(&4));
    g.apply("externalTotal", "", "", json!(90)).unwrap();
    g.apply("page", "", "", json!(30)).unwrap();
    assert_eq!(indices(&mut g).len(), 9);
    assert_eq!(g.ctx.current_page, 30);
}
#[test]
fn tall_detail_outside_window_contributes_to_offset_and_collapse_clamps() {
    let mut g = grid(100);
    g.apply("details", "", "", json!(true)).unwrap();
    g.apply("detail", "0", "", Value::Null).unwrap();
    g.apply("measure", "0", "", json!(300)).unwrap();
    g.render(1100., 200.).unwrap();
    let (start, _, before, _) = g.visible_window();
    assert_eq!((start, before), (17, 940));
    assert!(g.render(1100., 200.).unwrap().is_empty());
    g.apply("detail", "0", "", Value::Null).unwrap();
    let html = g.render(4100., 200.).unwrap();
    assert!(html.contains("data-row=\"99\""));
    assert_eq!(g.visible_window(), (91, 100, 3640, 0));
}
#[test]
fn tree_reveal_is_transient_and_invalid_links_are_atomic() {
    let mut g = grid(3);
    for (child, parent) in [("2", "1"), ("1", "0")] {
        g.apply("parent", child, "", json!(parent)).unwrap();
    }
    assert!(g.apply("parent", "0", "", json!("2")).is_err());
    assert_eq!(indices(&mut g), vec![0]);
    g.apply("filter", "", "score", json!("2")).unwrap();
    assert_eq!(indices(&mut g), vec![0, 1, 2]);
    let html = g.draw();
    assert!(html.contains("tree-depth-1"));
    assert!(html.contains("tree-depth-2"));
    g.apply("tree", "1", "", Value::Null).unwrap();
    assert_eq!(indices(&mut g), vec![0, 1]);
    g.apply("filter", "", "score", json!("")).unwrap();
    assert_eq!(indices(&mut g), vec![0]);
}
#[test]
fn flat_and_structured_order_agree() {
    for direction in ["asc", "desc", "none"] {
        for filter in ["", "1", "*2"] {
            let mut g = grid(40);
            g.apply("filter", "", "score", json!(filter)).unwrap();
            g.apply("sort", "", "score", json!(direction)).unwrap();
            g.apply("pageSize", "", "", json!(7)).unwrap();
            let flat = indices(&mut g);
            g.apply("details", "", "", json!(true)).unwrap();
            g.apply("detail", "1", "", Value::Null).unwrap();
            assert_eq!(indices(&mut g), flat);
        }
    }
}
#[test]
fn escape_and_validate_before_render() {
    let mut g = grid(1);
    g.apply("required", "", "score", json!(true)).unwrap();
    g.apply("cell", "0", "score", Value::Null).unwrap();
    assert!(g.draw().contains("role=\"alert\""));
    g.apply("cell", "0", "score", json!("<b>unsafe & \"text\"</b>"))
        .unwrap();
    let html = g.draw();
    assert!(html.contains("&lt;b&gt;unsafe &amp; &quot;text&quot;&lt;/b&gt;"));
    assert!(!html.contains("role=\"alert\""));
    assert!(!html.contains(" style="));
    assert!(
        g.apply("width", "", "score", json!("10px;color:red"))
            .is_err()
    );
    assert!(g.render(f64::NAN, 400.).is_err());
}

#[test]
fn resize_reverts_original_width_and_enforces_bounds() {
    let mut g = grid(2);
    g.apply("width", "", "score", json!(123)).unwrap();
    g.apply("resizeStart", "", "score", json!(77)).unwrap();
    g.apply("resizeTo", "", "score", json!(-100)).unwrap();
    assert!(g.draw().contains(r#"aria-valuenow="88""#));
    g.apply("resizeCancel", "", "score", Value::Null).unwrap();
    assert!(g.draw().contains(r#"aria-valuenow="123""#));
    assert!(g.apply("resizeStop", "", "score", json!(12)).is_err());
    g.apply("resizeStart", "", "score", json!(77)).unwrap();
    g.apply("resizeStop", "", "score", json!(10077)).unwrap();
    assert!(g.draw().contains(r#"aria-valuenow="10000""#));
    g.apply("resizable", "", "score", json!(false)).unwrap();
    assert!(!g.draw().contains(r#"role="separator""#));
    assert!(g.apply("resizeStart", "", "score", json!(77)).is_err());
}

#[test]
fn navigate_uses_visible_order_and_reveals_outside_window() {
    let mut g = grid(100);
    g.render(0., 160.).unwrap();
    g.apply("navigate", "0", "score", json!("Ctrl+End"))
        .unwrap();
    assert!(
        g.render(0., 160.)
            .unwrap()
            .contains(r#"data-scroll-target="3840""#)
    );
    assert_eq!(g.focus.as_ref().unwrap().0, 99);
    g.apply("navigate", "99", "score", json!("PageUp")).unwrap();
    assert_eq!(g.focus.as_ref().unwrap().0, 95);
    g.apply("sort", "", "score", json!("desc")).unwrap();
    g.apply("navigate", "95", "score", json!("ArrowDown"))
        .unwrap();
    assert_eq!(g.focus.as_ref().unwrap().0, 94);
    assert!(g.apply("navigate", "94", "score", json!("bad")).is_err());
}

#[test]
fn compressed_scroll_reaches_the_last_row_without_overshooting() {
    let total = 40_000_000;
    let height = 400;
    let (start, _, extent) = super::view::scroll_range(total, height, 0);
    assert_eq!(start, 0);
    assert!(extent <= 16_000_000);
    let (end, shift, _) = super::view::scroll_range(total, height, extent);
    assert_eq!(end + height, total);
    assert_eq!(end - shift, extent - height);
}

#[test]
fn header_and_filter_rows_track_aria_and_display_order() {
    let mut g = grid(3);
    let html = g.draw();
    assert!(html.contains(r#"aria-rowcount="5""#));
    assert!(html.contains(r#"class="line filter-grid" role="row" aria-rowindex="2""#));
    assert!(html.contains(r#"aria-rowindex="3""#));
    assert!(html.contains("body-cell-odd"));
    g.apply("group", "", "score", Value::Null).unwrap();
    g.apply("grouping", "", "", json!(false)).unwrap();
    g.apply("filtering", "", "", json!(false)).unwrap();
    let html = g.draw();
    assert!(html.contains(r#"aria-rowcount="4""#));
    assert!(!html.contains("<ui-grid-wasm-filter"));
    assert!(!html.contains(r#"data-action="group""#));
    assert!(g.apply("group", "", "score", Value::Null).is_err());
    assert!(g.ctx.group_by_columns.is_empty());
}

#[test]
fn selection_follows_the_current_page_but_survives_virtual_eviction() {
    let mut g = grid(100);
    g.apply("select", "1", "", json!(true)).unwrap();
    g.scroll = 2500;
    g.draw();
    assert!(g.selected.contains(&1));
    g.apply("pageSize", "", "", json!(4)).unwrap();
    g.refresh();
    assert!(g.selected.contains(&1));
    g.apply("page", "", "", json!(2)).unwrap();
    g.refresh();
    assert!(g.selected.is_empty());
    g.apply("select", "5", "", json!(true)).unwrap();
    g.apply("filter", "", "score", json!("99")).unwrap();
    g.refresh();
    assert!(g.selected.is_empty());
}

#[test]
fn editing_is_local_and_cancel_or_unchanged_commit_releases_the_editor() {
    let mut g = grid(6);
    assert!(g.apply("beginEdit", "1", "score", Value::Null).is_err());
    g.apply("editable", "", "", json!(true)).unwrap();
    assert!(!g.draw().contains("<input class=\"cell-editor\""));
    for end in ["cancelEdit", "edit"] {
        g.apply("beginEdit", "1", "score", Value::Null).unwrap();
        assert_eq!(g.draw().matches("<input class=\"cell-editor\"").count(), 1);
        g.apply(end, "1", "score", json!("1")).unwrap();
        assert!(!g.draw().contains("<input class=\"cell-editor\""));
    }
}

#[test]
fn range_uses_display_order_and_bulk_selection_stays_on_page() {
    let mut g = grid(8);
    g.apply("sort", "", "score", json!("desc")).unwrap();
    g.apply("pageSize", "", "", json!(4)).unwrap();
    g.apply("select", "5", "", json!(true)).unwrap();
    g.apply("selectRange", "7", "score", Value::Null).unwrap();
    assert_eq!(g.selected, [5, 6, 7].into());
    g.apply("selectAll", "", "", json!(true)).unwrap();
    assert_eq!(g.selected, [4, 5, 6, 7].into());
    assert!(g.apply("selectAll", "", "", Value::Null).is_err());
    assert_eq!(g.selected.len(), 4);
    g.apply("selectAll", "", "", json!(false)).unwrap();
    assert!(g.selected.is_empty());
}

#[test]
fn header_controls_and_row_states_follow_scalar_bindings() {
    let mut g = grid(3);
    g.apply("column", "", "team", json!("Team")).unwrap();
    assert!(g.apply("drop", "", "team", json!("score")).is_err());
    g.apply("moving", "", "", json!(true)).unwrap();
    g.apply("pinning", "", "", json!(true)).unwrap();
    g.apply("drop", "", "team", json!("score")).unwrap();
    assert_eq!(g.ctx.columns[0].name, "team");
    assert!(g.draw().contains("pin-menu-action"));
    g.apply("pin", "", "score", json!("left")).unwrap();
    let frame = g.draw();
    assert!(frame.contains("is-pinned-left-last"));
    assert!(frame.contains("data-action=\"unpin\""));
    g.apply("editable", "", "", json!(true)).unwrap();
    g.apply("edit", "1", "team", json!("West")).unwrap();
    assert_eq!(g.draw().matches("ui-grid-row-dirty").count(), 2);
    for state in ["saving", "error", "clean"] {
        g.apply("rowState", "1", "", json!(state)).unwrap();
        let html = g.draw();
        assert_eq!(
            html.matches(&format!("ui-grid-row-{state}")).count(),
            if state == "clean" { 0 } else { 2 }
        );
        assert!(!html.contains("ui-grid-row-dirty"));
    }
}

#[test]
fn unpin_restores_drag_order_even_after_a_view_restore() {
    let mut g = grid(1);
    for field in ["name", "team"] {
        g.apply("column", "", field, json!(field)).unwrap();
    }
    g.apply("move", "", "score", json!(1)).unwrap();
    g.apply("pin", "", "score", json!("right")).unwrap();
    assert_eq!(g.ctx.columns[2].name, "score");
    g.apply("save", "", "", Value::Null).unwrap();
    g.apply("move", "", "name", json!(1)).unwrap();
    g.apply("restore", "", "", Value::Null).unwrap();
    g.apply("pin", "", "score", json!("none")).unwrap();
    assert_eq!(g.ctx.columns[1].name, "score");
}

#[test]
fn external_page_labels_use_logical_offsets_without_reslicing() {
    let mut g = grid(6);
    g.apply("pageSize", "", "", json!(10)).unwrap();
    g.apply("externalTotal", "", "", json!(86)).unwrap();
    g.apply("page", "", "", json!(7)).unwrap();
    assert!(g.draw().contains("61-70 of 86"));
    assert_eq!(indices(&mut g).len(), 6);
    g.apply("page", "", "", json!(9)).unwrap();
    assert!(g.draw().contains("81-86 of 86"));
}

#[test]
fn csv_import_is_atomic_and_export_respects_selection_and_column_policy() {
    let mut g = grid(1);
    g.apply("column", "", "team", json!("Group")).unwrap();
    for invalid in [
        "id,Score\n2,3\n0,0",
        "id,Score\n1,3\n1,4",
        "other,Score\n1,3",
        "id,Score\n1",
    ] {
        assert!(g.apply("importCsv", "", "id", json!(invalid)).is_err());
        assert_eq!(g.keys.len(), 1);
    }
    g.apply(
        "importCsv",
        "",
        "id",
        json!("id,Score,Group\r\n1,3,\"A,B\"\r\n2,4,A"),
    )
    .unwrap();
    assert_eq!(g.values["team"][1], "A,B");
    g.apply("csvSelected", "", "", json!(true)).unwrap();
    g.apply("select", "1", "", json!(true)).unwrap();
    g.apply("csvSeparator", "", "", json!(";")).unwrap();
    assert_eq!(g.csv(), "Score;Group\n3;A,B");
    g.apply("csvSuppress", "", "team", json!(true)).unwrap();
    assert_eq!(g.csv(), "Score\n3");
}

#[test]
fn load_once_per_completion_at_both_ends() {
    let mut g = grid(100);
    g.apply("infiniteDown", "", "", json!(true)).unwrap();
    g.apply("infiniteUp", "", "", json!(true)).unwrap();
    assert!(!g.render(0., 200.).unwrap().contains("data-load=\"up\""));
    assert!(
        g.render(3800., 200.)
            .unwrap()
            .contains("data-load=\"down\"")
    );
    assert!(
        !g.render(3790., 200.)
            .unwrap()
            .contains("data-load=\"down\"")
    );
    g.apply("dataLoaded", "", "", Value::Null).unwrap();
    assert!(!g.render(2000., 200.).unwrap().contains("data-load=\"up\""));
    assert!(g.render(0., 200.).unwrap().contains("data-load=\"up\""));
}

#[test]
fn import_preserves_numeric_order_and_rejects_malformed_typed_cells() {
    let mut g = grid(2);
    g.apply("type", "", "score", json!("number")).unwrap();
    g.apply("sort", "", "score", json!("desc")).unwrap();
    assert!(
        g.apply("importCsv", "", "id", json!("id,Score\n2,91\n3,NaN"))
            .is_err()
    );
    assert_eq!(g.keys.len(), 2);
    g.apply("importCsv", "", "id", json!("id,Score\n2,91\n3,13"))
        .unwrap();
    assert_eq!(indices(&mut g), [2, 3, 1, 0]);
    assert_eq!(g.csv(), "Score\n91\n13\n1\n0");
}

#[test]
fn drag_paints_only_visited_rows_and_reverses_on_a_selected_start() {
    let mut g = grid(6);
    assert!(g.apply("paint", "0", "", json!(false)).is_err());
    g.apply("select", "3", "", json!(true)).unwrap();
    g.apply("paint", "0", "", json!(true)).unwrap();
    for key in ["3", "2", "0", "2"] {
        g.apply("paint", key, "", json!(false)).unwrap();
    }
    assert_eq!(g.selected, [0, 2, 3].into());
    g.apply("paint", "2", "", json!(true)).unwrap();
    g.apply("paint", "0", "", json!(false)).unwrap();
    assert_eq!(g.selected, [3].into());
    g.apply("selectAll", "", "", json!(false)).unwrap();
    assert!(g.apply("paint", "1", "", json!(false)).is_err());
    assert!(g.apply("paint", "1", "", Value::Null).is_err());
}

#[test]
fn checkbox_selection_is_page_scoped_and_survives_window_changes() {
    let mut g = grid(300);
    g.apply("pageSize", "", "", json!(100)).unwrap();
    g.apply("checkboxWidth", "", "", json!(30)).unwrap();
    g.apply("select", "1", "score", Value::Null).unwrap();
    assert!(g.selected.is_empty());
    g.apply("toggleAll", "", "", Value::Null).unwrap();
    assert_eq!(g.selected.len(), 100);
    let checked = r#"aria-label="Select all rows" aria-checked="true""#;
    assert!(g.render(0., 200.).unwrap().contains(checked));
    assert!(g.render(1000., 200.).unwrap().contains(checked));
    g.apply("checkKey", "25", super::CHECKBOX, Value::Null)
        .unwrap();
    assert!(!g.draw().contains(checked));
    assert_eq!(g.selected.len(), 99);
    g.apply("page", "", "", json!(2)).unwrap();
    assert!(!g.draw().contains(checked));
    assert!(g.selected.is_empty());
    assert!(!g.csv().contains(super::CHECKBOX));
}

#[test]
fn checkbox_column_reserves_its_name_only_when_enabled() {
    let mut g = grid(1);
    assert!(g.apply("checkboxWidth", "", "", json!(15)).is_err());
    g.apply("checkboxWidth", "", "", json!(34)).unwrap();
    assert!(
        g.apply("column", "", super::CHECKBOX, json!("Real"))
            .is_err()
    );
    g.apply("checkboxWidth", "", "", json!(0)).unwrap();
    assert!(!g.draw().contains("data-checkbox"));
    g.apply("column", "", super::CHECKBOX, json!("Real"))
        .unwrap();
    assert!(g.apply("checkboxWidth", "", "", json!(34)).is_err());
}

#[test]
fn nested_groups_follow_first_occurrence_in_sorted_input() {
    let mut g = grid(4);
    g.apply("column", "", "team", json!("Team")).unwrap();
    for (key, team) in [("0", "A"), ("1", "Z"), ("2", "A"), ("3", "Z")] {
        g.apply("cell", key, "team", json!(team)).unwrap();
    }
    g.apply("sort", "", "score", json!("desc")).unwrap();
    for name in ["team", "score"] {
        g.apply("group", "", name, Value::Null).unwrap();
    }
    assert_eq!(indices(&mut g), vec![3, 1, 2, 0]);
    assert_eq!(
        g.draw()
            .matches("class=\"group-row group-depth-1\"")
            .count(),
        4
    );
    g.apply("collapse", "team:Z|score:3", "", Value::Null)
        .unwrap();
    assert_eq!(indices(&mut g), vec![1, 2, 0]);
}

#[test]
fn detail_fallback_uses_escaped_name_then_key_and_preserves_the_slot() {
    let mut g = grid(2);
    g.apply("column", "", "name", json!("Name")).unwrap();
    g.apply("cell", "0", "name", json!("<Alice>")).unwrap();
    g.apply("details", "", "", json!(true)).unwrap();
    for key in ["0", "1"] {
        g.apply("detail", key, "score", Value::Null).unwrap();
    }
    let html = g.draw();
    assert!(html.contains(r#"<slot name="expandable-row-0"><p>&lt;Alice&gt;</p></slot>"#));
    assert!(html.contains(r#"<slot name="expandable-row-1"><p>1</p></slot>"#));
    assert!(html.contains(r#"aria-colspan="2""#));
    assert_eq!(g.focus, Some((1, "score".into())));
}

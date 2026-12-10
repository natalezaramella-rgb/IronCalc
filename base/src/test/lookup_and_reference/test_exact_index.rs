#![allow(clippy::unwrap_used)]

// Exact lookups go through an index of the searched column, built once per
// evaluation pass. These cases check that the index gives the same answers
// as the plain scan.

use crate::test::util::new_empty_model;

#[test]
fn many_lookups_on_one_range() {
    let mut model = new_empty_model();
    model._set("A1", "C1");
    model._set("A2", "c2");
    model._set("A3", "C2");
    model._set("A4", "42");
    model._set("A6", "TRUE");
    model._set("B1", "uno");
    model._set("B2", "due");
    model._set("B3", "due bis");
    model._set("B4", "numero");
    model._set("B5", "vuota");
    model._set("B6", "vero");
    model._set("D1", r#"=VLOOKUP("C2",A1:B6,2,FALSE)"#);
    model._set("D2", r#"=VLOOKUP("c1",A1:B6,2,FALSE)"#);
    model._set("D3", "=VLOOKUP(42,A1:B6,2,FALSE)");
    model._set("D4", "=VLOOKUP(0,A1:B6,2,FALSE)");
    model._set("D5", "=VLOOKUP(TRUE,A1:B6,2,FALSE)");
    model._set("D6", r#"=VLOOKUP("C3",A1:B6,2,FALSE)"#);
    model._set("D7", r#"=VLOOKUP("C*",A1:B6,2,FALSE)"#);
    model._set("D8", r#"=MATCH("C2",A1:A6,0)"#);
    model._set("D9", r#"=MATCH("zz",A1:A6,0)"#);
    model.evaluate();
    // the first match wins, case does not matter
    assert_eq!(model._get_text("D1"), "due");
    assert_eq!(model._get_text("D2"), "uno");
    assert_eq!(model._get_text("D3"), "numero");
    // an empty cell equals 0
    assert_eq!(model._get_text("D4"), "vuota");
    assert_eq!(model._get_text("D5"), "vero");
    assert_eq!(model._get_text("D6"), "#N/A");
    // wildcards still work
    assert_eq!(model._get_text("D7"), "uno");
    assert_eq!(model._get_text("D8"), "2");
    assert_eq!(model._get_text("D9"), "#N/A");
}

#[test]
fn index_follows_changes_between_evaluations() {
    let mut model = new_empty_model();
    model._set("A1", "x");
    model._set("A2", "y");
    model._set("B1", "1");
    model._set("B2", "2");
    model._set("D1", r#"=VLOOKUP("y",A1:B2,2,FALSE)"#);
    model.evaluate();
    assert_eq!(model._get_text("D1"), "2");
    model._set("A2", "z");
    model._set("A1", "y");
    model.evaluate();
    assert_eq!(model._get_text("D1"), "1");
}

#[test]
fn searched_column_computed_by_formulas() {
    let mut model = new_empty_model();
    model._set("A1", r#"="K"&1"#);
    model._set("A2", r#"="K"&2"#);
    model._set("B1", "10");
    model._set("B2", "20");
    model._set("D1", r#"=VLOOKUP("k2",A1:B2,2,FALSE)"#);
    model._set("D2", r#"=VLOOKUP("K1",A1:B2,2,FALSE)"#);
    model.evaluate();
    assert_eq!(model._get_text("D1"), "20");
    assert_eq!(model._get_text("D2"), "10");
}

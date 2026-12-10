#![allow(clippy::unwrap_used)]

// SUMIF/COUNTIF-like functions with a text criterion over a single column go
// through an index of the column, built once per evaluation pass. These cases
// check that the index gives the same answers as the plain scan.

use crate::test::util::new_empty_model;

#[test]
fn text_criteria_over_columns() {
    let mut model = new_empty_model();
    for (row, (code, amount)) in [("C1", "10"), ("c1", "5"), ("C2", "7"), ("12", "100"), ("C1", "x"), ("", "3")].iter().enumerate() {
        let r = row + 1;
        if !code.is_empty() {
            model._set(&format!("A{r}"), code);
        }
        model._set(&format!("B{r}"), amount);
    }
    model._set("D1", r#"=SUMIF(A1:A6,"C1",B1:B6)"#);
    model._set("D2", r#"=COUNTIF(A1:A6,"c1")"#);
    model._set("D3", r#"=SUMIF(A1:A6,"C9",B1:B6)"#);
    model._set("D4", r#"=AVERAGEIF(A1:A6,"C1",B1:B6)"#);
    model._set("D5", r#"=SUMIFS(B1:B6,A1:A6,"C2")"#);
    model._set("D6", r#"=SUMIF(A1:A6,"12",B1:B6)"#);
    model._set("D7", r#"=SUMIF(A1:A6,"C*",B1:B6)"#);
    model._set("D8", "=SUMIF(A1:A6,A3,B1:B6)");
    model._set("D9", r#"=MAXIFS(B1:B6,A1:A6,"C1")"#);
    model.evaluate();
    // case does not matter, text in the sum column is skipped
    assert_eq!(model._get_text("D1"), "15");
    assert_eq!(model._get_text("D2"), "3");
    assert_eq!(model._get_text("D3"), "0");
    assert_eq!(model._get_text("D4"), "7.5");
    assert_eq!(model._get_text("D5"), "7");
    // a numeric criterion and wildcards keep the scan
    assert_eq!(model._get_text("D6"), "100");
    assert_eq!(model._get_text("D7"), "22");
    assert_eq!(model._get_text("D8"), "7");
    assert_eq!(model._get_text("D9"), "10");
}

#[test]
fn errors_and_changes_between_evaluations() {
    let mut model = new_empty_model();
    model._set("A1", "K");
    model._set("A2", "K");
    model._set("A3", "J");
    model._set("B1", "1");
    model._set("B2", "=1/0");
    model._set("B3", "2");
    model._set("D1", r#"=SUMIF(A1:A3,"K",B1:B3)"#);
    model._set("D2", r#"=SUMIF(A1:A3,"J",B1:B3)"#);
    model._set("D3", r#"=COUNTIF(A1:A3,"K")"#);
    model.evaluate();
    assert_eq!(model._get_text("D1"), "#DIV/0!");
    assert_eq!(model._get_text("D2"), "2");
    assert_eq!(model._get_text("D3"), "2");
    model._set("B2", "4");
    model._set("A3", "K");
    model.evaluate();
    assert_eq!(model._get_text("D1"), "7");
    assert_eq!(model._get_text("D2"), "0");
    assert_eq!(model._get_text("D3"), "3");
}

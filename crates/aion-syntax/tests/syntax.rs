use aion_syntax::{Position, parse};

#[test]
fn valid_fixtures_and_spans() {
    let ast = parse(include_str!("../../../tests/compile-pass/limits.aion")).unwrap();
    assert_eq!(ast.module.text, "limits");
    assert_eq!(ast.function.text, "read_value");
    assert_eq!(ast.bindings.len(), 2);
    assert_eq!(ast.bindings[1].value.text, "2147483647");
    assert_eq!(
        ast.result.span.start,
        Position {
            line: 6,
            column: 12
        }
    );
    assert_eq!(ast.result.span.end.column, 14);
    assert_eq!(ast.span.end, Position { line: 7, column: 2 });
    assert!(
        parse(include_str!("../../../tests/compile-pass/minimal.aion"))
            .unwrap()
            .bindings
            .is_empty()
    );
}

#[test]
fn scalar_positions_and_newlines() {
    for nl in ["\r\n", "\r", "\n"] {
        let s = format!("// 🦀 {nl}\t🚀");
        let err = parse(&s).unwrap_err();
        assert_eq!(err[0].span.start, Position { line: 2, column: 2 });
        assert_eq!(err[0].span.end.column, 3);
    }
}

#[test]
fn unexpected_end_and_reserved_names() {
    for src in [
        "",
        "// only",
        "module let;",
        "module name; pub fn ifn() -> i32 { return 42;",
        "module n; pub fn a() -> i32 { return 1; } extra",
    ] {
        assert_eq!(parse(src).unwrap_err()[0].code, "E-PARSE-001");
    }
    let err = parse("module").unwrap_err();
    assert_eq!(err[0].span.start, err[0].span.end);
}

#[test]
fn recovery_is_bounded_and_ordered() {
    let s = "module a; pub fn f() -> i32 { let x = 1 return x }";
    let es = parse(s).unwrap_err();
    assert_eq!(es.len(), 2);
    assert!(es[0].span.start.column < es[1].span.start.column);
    let s = format!(
        "module a; pub fn f() -> i32 {{ {}return 1; }}",
        "let a=1 ".repeat(1000)
    );
    assert!(parse(&s).unwrap_err().len() <= 17);
}

#[test]
fn rejects_overflow_and_nested_expressions() {
    let src = |v: &str| format!("module m; pub fn f() -> i32 {{return {v};}}");
    assert_eq!(parse(&src("2147483648")).unwrap_err()[0].code, "E-LEX-002");
    assert!(parse(&src(&"(".repeat(100000))).is_err());
    assert!(parse(&src("unresolved")).is_ok()); // No semantic analysis yet.
}

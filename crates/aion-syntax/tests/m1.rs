use aion_syntax::{
    check,
    m1::{self, Exit, ExprKind},
};
use std::path::Path;

fn corpus(suite: &str, positive: bool) {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests")
        .join(suite)
        .join("m1");
    let mut files: Vec<_> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    files.sort();
    assert!(files.len() >= 20);
    for file in files {
        let src = std::fs::read_to_string(&file).unwrap();
        let result = check(&src);
        assert_eq!(result, check(&src), "nondeterministic: {file:?}");
        if positive {
            assert!(result.is_ok(), "{file:?}: {result:?}");
        } else {
            let expected = src.lines().next().unwrap().strip_prefix("// ").unwrap();
            let errors = result.expect_err("expected negative fixture");
            assert_eq!(errors.len(), 1, "{file:?}: {errors:?}");
            assert_eq!(errors[0].code, expected, "{file:?}");
        }
    }
}
#[test]
fn compile_pass() {
    corpus("compile-pass", true);
}
#[test]
fn compile_fail() {
    corpus("compile-fail", false);
}

#[test]
fn multiplication_binds_tighter_than_left_associative_subtraction() {
    let ast = m1::parse("module x; fn f()->i32{return 8-3-2*2;}").unwrap();
    let Exit::Return(expr) = &ast.functions[0].exit else {
        panic!()
    };
    let ExprKind::Binary(left, op, right) = &expr.kind else {
        panic!()
    };
    assert_eq!(op.text, "-");
    assert!(matches!(&left.kind,ExprKind::Binary(_,op,_) if op.text=="-"));
    assert!(matches!(&right.kind,ExprKind::Binary(_,op,_) if op.text=="*"));
}

#[test]
fn deterministic_errors_keep_original_and_avoid_unknown_type_cascades() {
    let source = "module x; fn f()->i32{\nlet a=missing;\nlet a=1;\nlet a=2;\nreturn a;}";
    let errors = check(source).unwrap_err();
    assert_eq!(
        errors.iter().map(|e| e.span.start.line).collect::<Vec<_>>(),
        [2, 3, 4]
    );
    for e in &errors[1..] {
        assert_eq!(e.related.as_ref().unwrap().start.line, 2);
    }
    let many = format!(
        "module a; fn f()->i32{{{} return 1;}}",
        "let x=0;".repeat(1024)
    );
    assert_eq!(check(&many).unwrap_err().len(), 32);
}

#[test]
fn depth_is_bounded_for_parentheses_calls_and_flat_chains() {
    for invalid in ["(".repeat(10000), "f(".repeat(10000), "1+".repeat(10000)] {
        let source = format!("module m; fn f()->i32{{return {invalid}1;}}");
        assert_eq!(check(&source).unwrap_err()[0].code, "E-PARSE-002");
    }
}

#[test]
fn mutation_smoke() {
    let source = include_str!("../../../tests/compile-pass/cart.aion");
    for (i, ch) in source.char_indices() {
        for token in ["", "🚀", "<", "(", "==", "//", "\0", "\r\n"] {
            let mut mutated = source.to_string();
            mutated.replace_range(i..i + ch.len_utf8(), token);
            assert_eq!(check(&mutated), check(&mutated));
        }
    }
}

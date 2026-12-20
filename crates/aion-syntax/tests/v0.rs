//! Compatibility boundaries for ADR-0002. A parse success is syntax-only.
use aion_syntax::parse;

fn check_body(body: &str) -> Result<(), &'static str> {
    let source = format!("module sample; pub fn main() -> i32 {{ {body} }}");
    parse(&source).map(|_| ()).map_err(|errors| errors[0].code)
}

#[test]
fn future_features_do_not_reserve_ordinary_names() {
    for name in ["var", "Option", "Result", "parallel", "component", "state"] {
        let body = format!("let {name} = 1; return {name};");
        assert_eq!(check_body(&body), Ok(()), "{name}");
    }
}

#[test]
fn name_resolution_is_a_separate_phase() {
    for body in [
        "return unknown;",
        "let a = b; let b = 1; return a;",
        "let a = a; return a;",
        "let a = 1; let a = 2; return a;",
    ] {
        assert_eq!(check_body(body), Ok(()), "{body}");
    }
}

#[test]
fn syntax_excludes_unimplemented_extensions() {
    for (body, code) in [
        ("var x = 1; return x;", "E-PARSE-001"),
        ("let mut x = 1; return x;", "E-PARSE-001"),
        ("let x = 1; x = 2; return x;", "E-PARSE-001"),
        ("return -1;", "E-LEX-001"),
        ("return x?;", "E-LEX-001"),
        ("return f();", "E-PARSE-001"),
        ("return 3 * 125;", "E-LEX-001"),
    ] {
        assert_eq!(check_body(body), Err(code), "{body}");
    }
}

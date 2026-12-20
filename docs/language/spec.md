# AION v0 · Syntax baseline 0.1

This grammar defines the compatibility baseline for the first prototype after [M0.1](../../AION/design/V0_DECISIONS.md). The checker recognizes syntax only. A syntactically valid program may refer to missing or duplicate names. No program is executed.

## Grammar

```ebnf
program = "module", id, ";", "pub", "fn", id, "(", ")", "->", "i32",
          "{", { binding }, "return", atom, ";", "}", EOF ;
binding = "let", id, "=", atom, ";" ;
atom    = id | integer ;
integer = digit, { digit } ;
id      = (letter | "_"), { letter | digit | "_" } ;
letter  = "A"…"Z" | "a"…"z" ;
digit   = "0"…"9" ;
```

Use UTF-8 without BOM. Tokens use maximal matches. The words `module`, `pub`, `fn`, `i32`, `let` and `return` are reserved. Integers are decimal 0 through 2147483647, with leading zeros permitted. Skip spaces, tabs, CR, LF, CRLF and `//` through line end. Unicode is permitted in comments. Lines and Unicode scalar columns start at 1, tabs count once and end offsets are exclusive.

[Valid example](../../templates/cli/src/main.aion) · [Missing terminator](../../tests/compile-fail/semicolon.aion)

`E-LEX-001` identifies an unsupported character, `002` an out-of-range number and `003` invalid UTF-8. `E-PARSE-001` indicates an expected token. Recovery inserts up to 16 missing statement terminators for analysis at a following let, return or closing brace. One further fatal error stops analysis. No source is rewritten.

## CLI

- `aion new NAME [--template cli]` creates `NAME/aion.toml` and `NAME/src/main.aion`. Use 1–64 ASCII letters, digits, underscores or hyphens, starting with a letter. Avoid reserved words. Hyphens become underscores in the module name.
- `aion check FILE [--json]` accepts a regular file up to 1 MiB. JSON mode writes a single [report](../../schemas/diagnostic.schema.json) to stdout. Human diagnostics use stderr.
- Exit 0 means accepted, 1 source error, 2 invalid usage or occupied name, 3 I/O or unavailable command, 4 resource limit. Errors without a source location have null range.

## Compatibility

Only the six listed words are reserved. A module contains exactly one public function. Its name need not be `main`. Bindings are initialized with atoms and the final return is mandatory. The grammar includes no assignment, unary minus, calls, nullable suffixes or error propagation operators. The following is valid syntax, including the identifier `var`.

```text
module sample;
pub fn amount() -> i32 {
    let var = 375;
    return var;
}
```

Changing the binding to `var amount = 375;` produces `E-PARSE-001`. A future mutable declaration must preserve existing identifiers or explicitly version the change. See [compatibility tests](../../crates/aion-syntax/tests/v0.rs).

## Future semantics

M1 should resolve each initializer before introducing the binding, reject duplicate names within the same scope and report the original declaration. Check i32 return compatibility separately. Ownership, effects, function calls, expressions, imports, runtime errors and platform capabilities require separate specifications and tests before use.

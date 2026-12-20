//! Feed a single input from a mutation runner. Diagnostics are expected.
use std::io::{self, Read};

fn main() -> io::Result<()> {
    let mut bytes = Vec::new();
    io::stdin().take(1_048_576).read_to_end(&mut bytes)?;
    if let Ok(input) = std::str::from_utf8(&bytes) {
        let _ = aion_syntax::parse(input);
        let _ = aion_syntax::check(input);
    }
    Ok(())
}

// The compiler doesn't look through a path resolved by another crate when it
// checks for overlapping implementations.
#[derive(Debug, because::Source)]
enum Source {
    Int(<u8 as core::str::FromStr>::Err),
}

fn main() {}

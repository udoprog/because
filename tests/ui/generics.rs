#[derive(because::Error)]
struct Error<T> {
    message: T,
}

#[derive(because::Error)]
struct Borrowed<'a> {
    message: &'a str,
}

#[derive(because::Source)]
enum Source<E> {
    Other(E),
}

#[derive(because::Source)]
enum Array<const N: usize> {
    Bytes([u8; N]),
}

fn main() {}

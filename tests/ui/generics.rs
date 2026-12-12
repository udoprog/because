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

#[derive(because::Message)]
#[message("Failed")]
struct NoParameters<>;

#[derive(because::Error)]
struct ErrorWhere
where
    u32: Copy,
{
    message: NoParameters,
}

#[derive(because::Message)]
#[message("Failed")]
struct MessageWhere
where
    u32: Copy;

#[derive(because::Source)]
enum SourceWhere
where
{
    Fmt(std::fmt::Error),
}

#[derive(because::Message)]
#[message("{_0}")]
struct Both<T>(T)
where
    T: std::fmt::Display;

fn main() {}

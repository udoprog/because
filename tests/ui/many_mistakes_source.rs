#[derive(Debug, because::Source)]
#[source(debug)]
#[source]
enum Source<T>
where
    T: Copy,
{
    Unit,
    #[source]
    #[source(other, debug, "text", display)]
    Many(#[source] u32, #[source(debug)] u32),
    #[source(nofrom)]
    Named {
        #[source]
        error: T,
    },
    Read(std::io::Error),
    Write(std::io::Error),
    // Could have been meant as `no_from`, so it isn't reported as a duplicate.
    #[source(nofrom)]
    Close(std::io::Error),
}

#[derive(because::Source)]
#[source(debug)]
struct Struct<T> {
    error: T,
}

fn main() {}

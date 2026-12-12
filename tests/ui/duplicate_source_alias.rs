use std::io;

#[derive(Debug, because::Source)]
enum Source {
    Read(io::Error),
    Write(std::io::Error),
}

fn main() {}

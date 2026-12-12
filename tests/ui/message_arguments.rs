#[derive(because::Message)]
enum Message {
    #[message("{} {}", .1, .name.len())]
    NoSuchField(String),
    #[message("{} {}", .0, .paths)]
    NoSuchName { path: String },
    #[message("{}", .0)]
    Unit,
    #[message("{} {} {}", .(0), .+, .0x0)]
    NotAField(String),
    #[message("{} {len} {}", _0.len(), f(&_0), len = _0.len())]
    Underscore(String),
    #[message("{} {len} {}", path.len(), &path, len = (*path).len())]
    Bare { path: String },
    #[message("{} {}", self.0, self.0.len())]
    OfSelf(String),
    #[message("{} {}", self.path, self.path.len())]
    NameOfSelf { path: String },
    #[message("Reading", .0.len(), 1 + .0.len(), len = .0.len())]
    Unused(String),
    #[message("{a} {}", a = 1, a = 2, 3)]
    Order,
    #[message("{}", 1 +)]
    Incomplete,
    #[message("{} {}", .0 .1 1)]
    NoComma(String),
    #[message("{a}", a =)]
    NoValue,
    #[message("{a} {0:y}", .5, b = _0)]
    Many(String),
}

fn main() {}

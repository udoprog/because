#[derive(because::Message)]
#[message("Failed")]
#[message]
enum Message<T>
where
    T: Copy,
{
    Missing,
    #[message]
    Bare(T),
    #[message = "Failed"]
    #[message("Failed")]
    #[message(1)]
    Repeated(#[message] u32, #[message("Failed")] u32),
    #[message(Failed)]
    NotString {
        #[message("Failed")]
        path: String,
    },
    #[message("Fine")]
    Fine,
    OnField(#[message("Failed")] u32),
}

#[derive(because::Message)]
#[message(Failed)]
#[message("Failed")]
struct Struct<T>(#[message] T);

#[derive(because::Message)]
#[message]
union Union<T: Copy> {
    a: T,
}

fn main() {}

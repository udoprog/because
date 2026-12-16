use because::Context;

#[derive(because::Error)]
#[message("Closed")]
struct Closed;

fn main() {
    let _ = None::<u32>.context(Closed);
}

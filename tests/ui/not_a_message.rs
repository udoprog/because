use because::Context;

fn main() {
    let _ = "x".parse::<u32>().context("Failed");
    let _ = "x".parse::<u32>().with_context(|| "Failed");
    let _ = None::<u32>.context("Failed");
}

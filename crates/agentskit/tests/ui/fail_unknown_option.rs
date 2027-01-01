/// An unknown attribute option is rejected.
#[agentskit::tool(title = "nope")]
async fn labelled(x: i64) -> i64 {
    x
}

fn main() {}

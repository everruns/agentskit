/// A call context after a model argument is rejected.
#[agentskit::tool]
async fn late(x: i64, ctx: agentskit::ToolCallContext) -> i64 {
    let _ = ctx;
    x
}

fn main() {}

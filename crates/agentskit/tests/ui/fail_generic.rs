/// Generic parameters are not supported.
#[agentskit::tool]
async fn identity<T>(value: T) -> T {
    value
}

fn main() {}

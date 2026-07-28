//@ run-rustfix

// Regression test for #85681: when multiple arguments have the same generic
// bound, the diagnostic must point at the argument that fails the bound.
fn consume(_x: u32, _a: impl Into<String>, _y: u32, _b: impl Into<String>) {}

fn main() {
    let owned = "owned".to_string();
    let borrowed = "borrowed";

    for (a, b) in &[(&owned, borrowed)] {
        let a: &String = a;
        consume(42, a, 43, b);
        //~^ ERROR the trait bound `String: From<&&str>` is not satisfied
    }
}

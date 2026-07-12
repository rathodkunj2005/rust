use std::fmt::Debug;

#[derive(Debug)]
struct Foo<B: Bar>(B::Item);

trait Bar {
    type Item: Debug;
}

fn foo<B: Bar>(f: Foo<B>) {
    println!("{f:?}"); //~ ERROR `B` doesn't implement `Debug`
}

struct Abc;

impl Bar for Abc {
    type Item = String;
}

fn main() {
    foo(Foo::<Abc>("a".into()));
}

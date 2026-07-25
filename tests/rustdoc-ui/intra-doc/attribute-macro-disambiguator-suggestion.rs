//@ edition: 2024

#![feature(macro_attr)]
#![deny(rustdoc::broken_intra_doc_links)]
//~^ NOTE lint level is defined here

mod example {}

#[macro_export]
macro_rules! example {
    attr() () => {};
}

/// [`example`](crate::example!)
//~^ ERROR incompatible link kind for `crate::example`
//~| NOTE this link resolved to an attribute macro, which is not a macro
//~| HELP to link to the attribute macro, prefix with `macro@`
pub fn documented() {}

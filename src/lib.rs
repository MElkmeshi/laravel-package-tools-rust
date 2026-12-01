#![doc = include_str!("../README.md")]

mod install;
mod package;

pub use install::InstallCommand;
pub use package::Package;

#[cfg(doctest)]
mod guide {
    include!(concat!(env!("OUT_DIR"), "/documentation.rs"));
}

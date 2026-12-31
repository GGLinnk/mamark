//! The Mamark native application.
#![forbid(unsafe_code)]

mod application;
mod commands;
mod constants;
mod error;
mod logging;
mod preview_session;
#[cfg(test)]
mod test_support;
mod transport;

pub use application::run;

//! Each command bound to the running process, and what it prints.

mod current_checkout;
mod dispatch;
mod release;
mod signing;
mod smoke;

pub use dispatch::dispatch;

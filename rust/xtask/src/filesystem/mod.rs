//! File operations whose errors name the path, and the guarded creation of private files.

mod constants;
mod containment;
mod error;
mod home;
mod operations;
mod private;
#[cfg(test)]
mod test_links;
mod walk;

pub use containment::lies_within;
pub use error::FilesystemError;
pub use home::expand_home;
pub use operations::{
    create_directories, create_new, file_name, read, read_directory, remove_file, resolve,
    try_exists, write,
};
pub use private::{in_private_directory, write_private};
#[cfg(test)]
pub use test_links::{link_directory, link_file};
pub use walk::walk;

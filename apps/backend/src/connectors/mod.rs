pub mod traits;
pub mod local;
pub mod google_drive;
pub mod factory;

pub use local::LocalConnector;
pub use google_drive::{GoogleDriveConnector, GoogleDriveConfig};
pub use factory::create_connector;

pub mod tests;

//! Cast updating itself from GitHub Releases: find a newer release, then
//! download its zip, check it is signed by the same certificate as the
//! running Cast.app, swap the bundles and start the new one.

mod bundle_install;
mod release_feed;

pub use bundle_install::{install_update, relaunch_when_exited, running_app_bundle};
pub use release_feed::{AppRelease, fetch_latest_release, is_newer_version};

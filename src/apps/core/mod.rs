use super::{generic::GenStep, App};

pub static APP: App = App {
    // Core has no application landing page. Its only web UI is Webmin.
    skip: &[GenStep::Landing],
    ..App::default()
};

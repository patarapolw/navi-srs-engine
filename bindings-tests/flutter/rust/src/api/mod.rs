//! This package's own Rust API: nothing but frb's setup. The engine's types and
//! methods come from scanning navi-srs (see flutter_rust_bridge.yaml).

#[flutter_rust_bridge::frb(init)]
pub fn init_app() {
    flutter_rust_bridge::setup_default_user_utils();
}

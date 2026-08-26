fn main() {
    println!("cargo:rerun-if-changed=assets/windows/monsterhall.ico");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let mut resource = winresource::WindowsResource::new();
    resource.set_icon("assets/windows/monsterhall.ico");
    resource
        .compile()
        .expect("Windows icon and executable metadata should compile");
}

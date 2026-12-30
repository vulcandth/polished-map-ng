//! Embed the Windows icon and the product version in the desktop executable.
fn main() {
    println!("cargo:rerun-if-changed=app.rc");
    println!("cargo:rerun-if-changed=assets/application/app.ico");
    println!("cargo:rerun-if-env-changed=POLISHED_MAP_DEV_COMMIT");
    let version = env!("CARGO_PKG_VERSION");
    let dev = std::env::var_os("POLISHED_MAP_DEV_COMMIT").is_some();
    let label = if dev { "-dev" } else { "" };
    let macros = [
        format!("NG_NUMERIC_VERSION={},0", version.replace('.', ",")),
        format!("NG_VERSION=\"{version}{label}\""),
        format!("NG_FLAGS={}", if dev { 2 } else { 0 }),
    ];
    embed_resource::compile("app.rc", macros)
        .manifest_required()
        .expect("compile the application resources");
}

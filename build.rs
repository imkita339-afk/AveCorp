fn main() {
    println!("cargo:rerun-if-changed=ui/icon.ico");
    winresource::WindowsResource::new()
        .set_icon("ui/icon.ico")
        .set("FileDescription", "AveCorp")
        .set("ProductName", "AveCorp")
        .compile()
        .expect("Windows resource compiler");
}

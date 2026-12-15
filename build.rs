fn main() {
    windows_rdl::reader()
        .input("src/method.rdl")
        .reference_default()
        .output("src/method.winmd")
        .write()
        .unwrap();

    windows_bindgen::builder()
        .input("src/method.winmd")
        .input_default()
        .filter("foo")
        .output("src/bindings.rs")
        .write();
}
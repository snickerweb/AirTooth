fn main() {
    // Symbol und Versionsangaben in die exe schreiben.
    let mut res = winresource::WindowsResource::new();
    res.set_icon("icons/app.ico").set("ProductName", "AirTooth").set("FileDescription", "AirTooth");
    res.compile().expect("Ressourcen konnten nicht eingebaut werden");
    println!("cargo:rerun-if-changed=icons/app.ico");
}

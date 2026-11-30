fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let manifest = std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR не задан");
    let icon = format!("{manifest}/../composeApp/src/jvmMain/resources/image.ico");

    let mut resource = winresource::WindowsResource::new();
    resource.set_icon(&icon);
    resource.compile().expect("не удалось встроить иконку в Windows-исполняемый файл");
}

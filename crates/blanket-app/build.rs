fn main() {
    embed_resource::compile("blanket.rc", embed_resource::NONE)
        .manifest_optional()
        .unwrap();
    windows_reactor_setup::as_self_contained();
}

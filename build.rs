use swift_rs::SwiftLinker;

fn main() {
    SwiftLinker::new("26.0")
    .with_package("translator-lib", "./translator-lib/")
    .link();
}

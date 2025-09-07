use swift_rs::SwiftLinker;

fn main() {
    println!("cargo:rustc-env=MACOSX_DEPLOYMENT_TARGET=26.0");
    SwiftLinker::new("26.0")
        .with_package("translator-lib", "./translator-lib/")
        .link();
}

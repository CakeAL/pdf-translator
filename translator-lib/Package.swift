// swift-tools-version: 6.1
// The swift-tools-version declares the minimum version of Swift required to build this package.

import PackageDescription

let package = Package(
    name: "translator-lib",
    platforms: [
        .macOS(.v15)
    ],
    products: [
        // Products define the executables and libraries a package produces, making them visible to other packages.
        .library(
            name: "translator-lib",
            type: .static,
            targets: ["translator-lib"]),
    ],
    dependencies: [
        .package(url: "https://github.com/Brendonovich/swift-rs", from: "1.0.7")
    ],
    targets: [
        // Targets are the basic building blocks of a package, defining a module or a test suite.
        // Targets can depend on other targets in this package and products from dependencies.
        .target(
            name: "translator-lib",
            dependencies: [.product(name: "SwiftRs", package: "swift-rs")],
        ),
        .testTarget(
            name: "translator-libTests",
            dependencies: ["translator-lib"]
        ),
    ]
)

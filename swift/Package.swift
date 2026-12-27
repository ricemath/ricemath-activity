// swift-tools-version: 6.0
// Copyright (c) 2026 Kevin J. Rice
import PackageDescription

let package = Package(
    name: "RiceMathActivity",
    products: [
        .library(name: "RiceMathActivity", targets: ["RiceMathActivity"]),
        .executable(name: "RiceMathActivityExample", targets: ["RiceMathActivityExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathActivity", path: "Sources/CRiceMathActivity"),
        .target(name: "RiceMathActivity", dependencies: ["CRiceMathActivity"]),
        .executableTarget(name: "RiceMathActivityExample", dependencies: ["RiceMathActivity"]),
        .testTarget(
            name: "RiceMathActivityTests",
            dependencies: ["RiceMathActivity"],
            path: "tests/RiceMathActivityTests"
        ),
    ],
    swiftLanguageModes: [.v6]
)

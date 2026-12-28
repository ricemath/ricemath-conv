// swift-tools-version:6.0
import PackageDescription

let package = Package(
    name: "RiceMathConv",
    products: [
        .library(name: "RiceMathConv", targets: ["RiceMathConv"]),
        .executable(name: "RiceMathConvExample", targets: ["RiceMathConvExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathConv", path: "Sources/CRiceMathConv"),
        .target(name: "RiceMathConv", dependencies: ["CRiceMathConv"]),
        .executableTarget(name: "RiceMathConvExample", dependencies: ["RiceMathConv"]),
        .testTarget(
            name: "RiceMathConvTests",
            dependencies: ["RiceMathConv"],
            path: "tests/RiceMathConvTests"
        ),
    ],
    swiftLanguageModes: [.v6]
)

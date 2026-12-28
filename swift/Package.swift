// swift-tools-version:6.0
import PackageDescription

let package = Package(
    name: "RiceMathFluidChannel",
    products: [
        .library(name: "RiceMathFluidChannel", targets: ["RiceMathFluidChannel"]),
        .executable(name: "RiceMathFluidChannelExample", targets: ["RiceMathFluidChannelExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathFluidChannel", path: "Sources/CRiceMathFluidChannel"),
        .target(name: "RiceMathFluidChannel", dependencies: ["CRiceMathFluidChannel"]),
        .executableTarget(
            name: "RiceMathFluidChannelExample", dependencies: ["RiceMathFluidChannel"]),
        .testTarget(
            name: "RiceMathFluidChannelTests", dependencies: ["RiceMathFluidChannel"],
            path: "tests/RiceMathFluidChannelTests"),
    ],
    swiftLanguageModes: [.v6]
)

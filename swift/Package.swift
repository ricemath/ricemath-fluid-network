// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "RiceMathFluidNetwork",
    products: [
        .library(name: "RiceMathFluidNetwork", targets: ["RiceMathFluidNetwork"]),
        .executable(name: "RiceMathFluidNetworkExample", targets: ["RiceMathFluidNetworkExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathFluidNetwork"),
        .target(
            name: "RiceMathFluidNetwork",
            dependencies: ["CRiceMathFluidNetwork"]
        ),
        .executableTarget(
            name: "RiceMathFluidNetworkExample",
            dependencies: ["RiceMathFluidNetwork"]
        ),
        .testTarget(
            name: "RiceMathFluidNetworkTests",
            dependencies: ["RiceMathFluidNetwork"],
            path: "tests/RiceMathFluidNetworkTests"
        ),
    ],
    swiftLanguageModes: [.v6]
)

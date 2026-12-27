// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "RiceMathFortranIo",
    products: [
        .library(name: "RiceMathFortranIo", targets: ["RiceMathFortranIo"]),
        .executable(name: "RiceMathFortranIoExample", targets: ["RiceMathFortranIoExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathFortranIo", path: "Sources/CRiceMathFortranIo"),
        .target(name: "RiceMathFortranIo", dependencies: ["CRiceMathFortranIo"]),
        .executableTarget(name: "RiceMathFortranIoExample", dependencies: ["RiceMathFortranIo"]),
        .testTarget(
            name: "RiceMathFortranIoTests",
            dependencies: ["RiceMathFortranIo"],
            path: "tests/RiceMathFortranIoTests"
        ),
    ],
    swiftLanguageModes: [.v6]
)

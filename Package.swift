// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "CKCS",
    platforms: [.macOS(.v13)],
    products: [.executable(name: "ckcs", targets: ["CKCS"])],
    targets: [
        .executableTarget(name: "CKCS"),
        .testTarget(name: "CKCSTests", dependencies: ["CKCS"]),
    ],
    swiftLanguageModes: [.v5]
)

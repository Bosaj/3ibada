// swift-tools-version:5.9
import PackageDescription

let package = Package(
    name: "IbadaKit",
    platforms: [.iOS(.v17), .macOS(.v14)],
    products: [.library(name: "IbadaKit", targets: ["IbadaKit"])],
    targets: [
        .target(name: "IbadaKit"),
        .testTarget(name: "IbadaKitTests", dependencies: ["IbadaKit"]),
    ]
)

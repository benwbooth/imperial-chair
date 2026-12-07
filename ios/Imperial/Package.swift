// swift-tools-version: 6.2

import PackageDescription

let simulator = Context.environment["ACORN_PLATFORM"] == "simulator"
let rustLib = Context.packageDirectory + "/rust/target/" + (simulator ? "aarch64-apple-ios-sim" : "aarch64-apple-ios") + "/release"

let package = Package(
    name: "Imperial",
    platforms: [
        .iOS("26.1"),
        .macOS(.v15),
    ],
    products: [
        .library(name: "Imperial", targets: ["ImperialApp"]),
        .library(name: "ImperialUI", targets: ["ImperialUI"]),
    ],
    dependencies: [
        .package(path: "../../../acorn/AcornKit"),
    ],
    targets: [
        .target(
            name: "ImperialApp",
            dependencies: ["ImperialUI", "AcornKit"],
            swiftSettings: [.swiftLanguageMode(.v5)],
            linkerSettings: [
                .unsafeFlags(["-L", rustLib]),
                .linkedLibrary("imperial_ios"),
                .linkedFramework("Security"),
                .linkedFramework("CoreFoundation"),
            ]
        ),
        .target(
            name: "ImperialUI",
            dependencies: ["AcornKit", "ImperialClient"],
            swiftSettings: [.swiftLanguageMode(.v5)]
        ),
        .target(
            name: "ImperialClient",
            dependencies: ["ImperialClientFFI"],
            swiftSettings: [.swiftLanguageMode(.v5)]
        ),
        .target(name: "ImperialClientFFI"),
    ]
)

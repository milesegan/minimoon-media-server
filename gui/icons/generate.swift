#!/usr/bin/env swift
// Draws the app icon in every form the installers need: "oll" from the app's name, hanging from the
// top edge and standing over a server. The server tells it apart from the Ollumo player's icon.
// Needs Xcode. Run from gui/icons after changing the art: swift generate.swift
import AppKit

/// In 1024ths of the tile's height, from its horizontal centre and its top. The letters are the ones
/// in gui/src/ui/letters.rs, and the server's top is one stem under them.
let stem: CGFloat = 116, space: CGFloat = 50, ring = 4 * stem, hole: CGFloat = 0.5
let baseline: CGFloat = 716, serverTop = baseline + stem, light: CGFloat = 72

func color(_ hex: Int) -> CGColor {
    CGColor(srgbRed: CGFloat(hex >> 16) / 255, green: CGFloat(hex >> 8 & 255) / 255, blue: CGFloat(hex & 255) / 255, alpha: 1)
}
let pine = color(0x1F4B41), gold = color(0xF3BD4B), cream = color(0xF5ECDD), ground = color(0x0C1311)

/// `margin` is the clear space around the tile, as a share of the picture. macOS adds its own to
/// the layered icon, so that one has none and square corners.
func render(_ pixels: Int, margin: CGFloat) -> Data {
    let ctx = CGContext(
        data: nil, width: pixels, height: pixels, bitsPerComponent: 8, bytesPerRow: 0,
        space: CGColorSpace(name: CGColorSpace.sRGB)!, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!
    let size = CGFloat(pixels), side = size * (1 - 2 * margin), unit = side / 1024
    if margin > 0 {
        let tile = CGRect(x: size * margin, y: size * margin, width: side, height: side)
        ctx.addPath(CGPath(roundedRect: tile, cornerWidth: side * 0.225, cornerHeight: side * 0.225, transform: nil))
        ctx.clip()
    }
    ctx.translateBy(x: size / 2, y: size * (1 - margin))
    ctx.scaleBy(x: unit, y: -unit)
    func fill(_ color: CGColor, _ rect: CGRect) {
        ctx.setFillColor(color)
        ctx.fill(rect)
    }
    func disc(_ x: CGFloat, _ y: CGFloat, _ r: CGFloat) {
        ctx.addEllipse(in: CGRect(x: x - r, y: y - r, width: 2 * r, height: 2 * r))
    }
    fill(pine, CGRect(x: -512, y: 0, width: 1024, height: 1024))
    // At least a pixel between the l's, which otherwise merge in the smallest icons.
    let gap = max(space, 1 / unit), left = -(ring + 2 * gap + 2 * stem) / 2
    for n in [CGFloat(0), 1] {
        fill(cream, CGRect(x: left + ring + gap + n * (stem + gap), y: 0, width: stem, height: baseline))
    }
    ctx.setFillColor(gold)
    disc(left + ring / 2, baseline - ring / 2, ring / 2)
    disc(left + ring / 2, baseline - ring / 2, ring / 2 * hole)
    ctx.fillPath(using: .evenOdd)
    fill(ground, CGRect(x: -512, y: serverTop, width: 1024, height: 1024 - serverTop))
    // The server's light, under the last l.
    ctx.setFillColor(gold)
    disc(left + ring + 2 * gap + 1.5 * stem, (serverTop + 1024) / 2, light / 2)
    ctx.fillPath()
    return NSBitmapImageRep(cgImage: ctx.makeImage()!).representation(using: .png, properties: [:])!
}

let files = FileManager.default
let here = URL(fileURLWithPath: files.currentDirectoryPath)
guard files.fileExists(atPath: here.appendingPathComponent("AppIcon.icon/icon.json").path) else {
    fatalError("Run this from gui/icons")
}
let work = files.temporaryDirectory.appendingPathComponent(UUID().uuidString)
let iconset = work.appendingPathComponent("icon.iconset")
try files.createDirectory(at: iconset, withIntermediateDirectories: true)
defer { try? files.removeItem(at: work) }

func run(_ tool: String, _ arguments: [String]) throws {
    let process = Process()
    process.executableURL = URL(fileURLWithPath: tool)
    process.arguments = arguments
    process.standardOutput = FileHandle.nullDevice
    try process.run()
    process.waitUntilExit()
    guard process.terminationStatus == 0 else { fatalError("\(tool) failed") }
}

// macOS 15 and earlier show this as it is, margins and all.
let margin: CGFloat = 100 / 1024
for points in [16, 32, 128, 256, 512] {
    for scale in [1, 2] {
        let name = "icon_\(points)x\(points)\(scale == 2 ? "@2x" : "").png"
        try render(points * scale, margin: margin).write(to: iconset.appendingPathComponent(name))
    }
}
try run("/usr/bin/iconutil", ["-c", "icns", "-o", here.appendingPathComponent("icon.icns").path, iconset.path])

// macOS 26 and later round the layered icon's corners themselves.
try render(1024, margin: 0).write(to: here.appendingPathComponent("AppIcon.icon/Assets/AppIcon.png"))
try run("/usr/bin/xcrun", [
    "actool", here.appendingPathComponent("AppIcon.icon").path, "--compile", work.path, "--app-icon", "AppIcon",
    "--platform", "macosx", "--minimum-deployment-target", "11.0", "--output-partial-info-plist",
    work.appendingPathComponent("partial.plist").path,
])
try Data(contentsOf: work.appendingPathComponent("Assets.car")).write(to: here.appendingPathComponent("Assets.car"))

// Windows: PNG pictures in one .ico, with little room around them.
let sizes = [16, 24, 32, 48, 64, 128, 256]
let pictures = sizes.map { render($0, margin: 1 / 32) }
var ico = Data()
func append<T: FixedWidthInteger>(_ value: T) { withUnsafeBytes(of: value.littleEndian) { ico.append(contentsOf: $0) } }
for value in [0, 1, UInt16(sizes.count)] { append(value) }
var offset = 6 + 16 * sizes.count
for (size, picture) in zip(sizes, pictures) {
    let side = UInt8(size % 256)
    ico.append(contentsOf: [side, side, 0, 0])
    append(UInt16(1))
    append(UInt16(32))
    append(UInt32(picture.count))
    append(UInt32(offset))
    offset += picture.count
}
pictures.forEach { ico.append($0) }
try ico.write(to: here.appendingPathComponent("icon.ico"))

// For Linux packages.
for (name, pixels) in [("32x32", 32), ("128x128", 128), ("128x128@2x", 256), ("icon", 1024)] {
    try render(pixels, margin: margin).write(to: here.appendingPathComponent("\(name).png"))
}

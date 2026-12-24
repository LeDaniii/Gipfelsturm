// Das Bergzeichen aus docs/berg.svg in jeder Finder-Größe direkt zeichnen.
import AppKit

func color(_ r: Int, _ g: Int, _ b: Int) -> NSColor {
    NSColor(srgbRed: CGFloat(r)/255, green: CGFloat(g)/255, blue: CGFloat(b)/255, alpha: 1)
}

func peak(_ vertices: [(CGFloat, CGFloat)], _ fill: NSColor) {
    let path = NSBezierPath()
    for (i, p) in vertices.enumerated() {
        let v = NSPoint(x: p.0, y: 64 - p.1)
        if i == 0 { path.move(to: v) } else { path.line(to: v) }
    }
    path.close()
    fill.setFill()
    path.fill()
}

for size in [16, 32, 128, 256, 512] {
    for scale in [1, 2] {
        let pixels = size * scale
        let image = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: pixels, pixelsHigh: pixels,
            bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true, isPlanar: false,
            colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)!
        NSGraphicsContext.saveGraphicsState()
        NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: image)!
        let unit = CGFloat(pixels) / 80
        NSGraphicsContext.current!.cgContext.scaleBy(x: unit, y: unit)
        NSGraphicsContext.current!.cgContext.translateBy(x: 8, y: 8)
        color(6, 24, 46).setFill()
        NSBezierPath(roundedRect: NSRect(x: 0, y: 0, width: 64, height: 64), xRadius: 13, yRadius: 13).fill()
        peak([(7,49), (30,13), (39,27), (32,37), (29,32), (18,49)], color(255,93,41))
        peak([(25,49), (44,23), (59,49), (47,49), (43,40), (37,49)], .white)
        NSGraphicsContext.restoreGraphicsState()
        let suffix = scale == 1 ? "" : "@2x"
        let file = "Gipfelsturm.iconset/icon_\(size)x\(size)\(suffix).png"
        try image.representation(using: .png, properties: [:])!.write(to: URL(fileURLWithPath: file))
    }
}

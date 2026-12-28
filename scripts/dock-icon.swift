// Lay out the standard plugin mark inside the same macOS safe area as Ravenswatch.
import AppKit

let source = URL(fileURLWithPath: CommandLine.arguments[1])
let destination = URL(fileURLWithPath: CommandLine.arguments[2])
let mark = NSImage(contentsOf: source)!
let tile = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: 512, pixelsHigh: 512,
                            bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true,
                            isPlanar: false, colorSpaceName: .deviceRGB,
                            bytesPerRow: 0, bitsPerPixel: 0)!
NSGraphicsContext.saveGraphicsState()
NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: tile)
NSGraphicsContext.current?.imageInterpolation = .high
mark.draw(in: NSRect(x: 50, y: 50, width: 412, height: 412))
NSGraphicsContext.restoreGraphicsState()
try tile.representation(using: .png, properties: [:])!.write(to: destination)

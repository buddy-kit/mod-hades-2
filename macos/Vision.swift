import AppKit
import ScreenCaptureKit
import Vision

private let gameID = "com.supergiantgames.macos.hades2"

func recognize(_ image: CGImage) throws -> [String] {
    let request = VNRecognizeTextRequest()
    request.recognitionLevel = .accurate
    request.recognitionLanguages = ["en-US"]
    request.usesLanguageCorrection = false
    request.minimumTextHeight = 0.016
    try VNImageRequestHandler(cgImage: image).perform([request])
    return (request.results ?? []).prefix(100).compactMap {
        guard let candidate = $0.topCandidates(1).first, candidate.confidence >= 0.65 else { return nil }
        return String(candidate.string.prefix(120))
    }
}

func fixture() throws -> [String] {
    let width = 1280, height = 800
    let ctx = CGContext(data: nil, width: width, height: height, bitsPerComponent: 8,
        bytesPerRow: width * 4, space: CGColorSpaceCreateDeviceRGB(),
        bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!
    ctx.setFillColor(CGColor(red: 0.08, green: 0.06, blue: 0.16, alpha: 1))
    ctx.fill(CGRect(x: 0, y: 0, width: width, height: height))
    for (index, label) in ["Boons of Zeus", "Heaven Strike", "Ionic Gain", "Storm Ring"].enumerated() {
        let font = CTFontCreateWithName("Georgia" as CFString, 42, nil)
        let line = CTLineCreateWithAttributedString(NSAttributedString(string: label,
            attributes: [.font: font, .foregroundColor: NSColor.white]))
        ctx.textPosition = CGPoint(x: 230, y: 660 - 150 * index)
        CTLineDraw(line, ctx)
    }
    return try recognize(ctx.makeImage()!)
}

private func bannerFont() -> NSFont {
    if let path = ProcessInfo.processInfo.environment["HADES2_P22_FONT"],
       let provider = CGDataProvider(url: URL(fileURLWithPath: path) as CFURL),
       let face = CGFont(provider) {
        return CTFontCreateWithGraphicsFont(face, 15, nil, nil) as NSFont
    }
    return NSFont.systemFont(ofSize: 15, weight: .semibold)
}

@MainActor final class Banner {
    let panel = NSPanel(contentRect: .zero, styleMask: [.borderless, .nonactivatingPanel],
                        backing: .buffered, defer: false)
    let text = NSTextField(wrappingLabelWithString: "")
    var expires: Timer?
    init() {
        panel.level = .floating
        panel.collectionBehavior = [.canJoinAllSpaces, .fullScreenAuxiliary, .ignoresCycle]
        panel.ignoresMouseEvents = true
        panel.isReleasedWhenClosed = false
        panel.backgroundColor = NSColor(red: 0.055, green: 0.08, blue: 0.14, alpha: 0.96)
        text.textColor = NSColor(red: 0.52, green: 0.97, blue: 0.8, alpha: 1)
        text.font = bannerFont()
        text.alignment = .center
        panel.contentView?.addSubview(text)
        NSWorkspace.shared.notificationCenter.addObserver(self, selector: #selector(clear),
            name: NSWorkspace.didActivateApplicationNotification, object: nil)
    }
    @objc func clear() {
        panel.orderOut(nil)
    }
    func update(_ message: String?, _ frame: CGRect) {
        expires?.invalidate()
        guard let message, !message.isEmpty, let main = NSScreen.screens.first,
              NSWorkspace.shared.frontmostApplication?.bundleIdentifier == gameID else {
            clear()
            return
        }
        let width = min(frame.width * 0.78, 650)
        text.stringValue = message
        let box = CGRect(x: frame.midX - width / 2, y: main.frame.maxY - frame.minY - 72,
                         width: width, height: 56)
        panel.setFrame(box, display: true)
        text.frame = CGRect(x: 12, y: 6, width: width - 24, height: 42)
        panel.orderFrontRegardless()
        expires = Timer.scheduledTimer(withTimeInterval: 1.3, repeats: false) { [weak self] _ in
            Task { @MainActor in self?.clear() }
        }
    }
}

@main struct Capture {
    static func send(_ lines: [String]) throws -> String? {
        var data = try JSONEncoder().encode(lines)
        data.append(10)
        FileHandle.standardOutput.write(data)
        guard let line = readLine() else { exit(0) }
        return try JSONDecoder().decode(String?.self, from: Data(line.utf8))
    }
    @MainActor static func main() async throws {
        if CommandLine.arguments.dropFirst().first == "--list-underground" {
            let names = CTFontManagerCopyAvailablePostScriptNames() as? [String] ?? []
            for name in names where name.localizedCaseInsensitiveContains("underground") {
                let font = CTFontCreateWithName(name as CFString, 15, nil)
                if let url = CTFontCopyAttribute(font, kCTFontURLAttribute) as? URL {
                    print(name + "\t" + url.path)
                }
            }
            return
        }
        if CommandLine.arguments.dropFirst().first == "--fixture" {
            print(String(decoding: try JSONEncoder().encode(fixture()), as: UTF8.self))
            return
        }
        guard CommandLine.arguments.dropFirst().first == "--observe" else { exit(64) }
        guard CGPreflightScreenCaptureAccess() || CGRequestScreenCaptureAccess() else { exit(77) }
        _ = NSApplication.shared
        NSApp.setActivationPolicy(.accessory)
        let banner = Banner()
        var window: SCWindow?
        var nextRefresh = Date.distantPast
        while getppid() != 1 {
            let front = NSWorkspace.shared.frontmostApplication
            guard front?.bundleIdentifier == gameID else {
                banner.clear()
                window = nil
                _ = try send([])
                try await Task.sleep(nanoseconds: 600_000_000)
                continue
            }
            do {
                if window == nil || Date() > nextRefresh {
                    let content = try await SCShareableContent.excludingDesktopWindows(true, onScreenWindowsOnly: true)
                    window = content.windows.filter {
                        $0.owningApplication?.bundleIdentifier == gameID &&
                        $0.owningApplication?.processID == front?.processIdentifier &&
                        $0.windowLayer == 0 && $0.frame.width > 480 && $0.frame.height > 300
                    }.max { $0.frame.width < $1.frame.width }
                    nextRefresh = Date().addingTimeInterval(2)
                }
                if let target = window {
                    let filter = SCContentFilter(desktopIndependentWindow: target)
                    let config = SCStreamConfiguration()
                    config.width = 1440
                    config.height = min(1440, Int(1440 * target.frame.height / target.frame.width))
                    config.showsCursor = false
                    let image = try await SCScreenshotManager.captureImage(contentFilter: filter, configuration: config)
                    let lines = try await Task.detached(priority: .utility) { try recognize(image) }.value
                    let message = try send(lines)
                    banner.update(message, target.frame)
                } else {
                    banner.clear()
                    _ = try send([])
                }
            } catch {
                banner.clear()
                window = nil
                _ = try send([])
            }
            try await Task.sleep(nanoseconds: 400_000_000)
        }
    }
}

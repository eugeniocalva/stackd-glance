// The Mac part. Called from src/platform/macos.rs. Runs in Apple's sandbox and asks for no permission.
// It never reads keys, window titles or the picture on the screen.

import AppKit
import CoreAudio
import CoreMediaIO
import IOKit.pwr_mgt
import ServiceManagement

// MARK: - What is going on

private func audioIDs(_ object: AudioObjectID, _ selector: AudioObjectPropertySelector,
                      _ scope: AudioObjectPropertyScope = kAudioObjectPropertyScopeGlobal) -> [AudioObjectID] {
    var address = AudioObjectPropertyAddress(mSelector: selector, mScope: scope, mElement: kAudioObjectPropertyElementMain)
    var size: UInt32 = 0
    guard AudioObjectGetPropertyDataSize(object, &address, 0, nil, &size) == noErr, size > 0 else { return [] }
    var ids = [AudioObjectID](repeating: 0, count: Int(size) / MemoryLayout<AudioObjectID>.size)
    return AudioObjectGetPropertyData(object, &address, 0, nil, &size, &ids) == noErr ? ids : []
}

private func audioNumber(_ object: AudioObjectID, _ selector: AudioObjectPropertySelector) -> UInt32 {
    var address = AudioObjectPropertyAddress(mSelector: selector, mScope: kAudioObjectPropertyScopeGlobal, mElement: kAudioObjectPropertyElementMain)
    var value: UInt32 = 0
    var size = UInt32(MemoryLayout<UInt32>.size)
    return AudioObjectGetPropertyData(object, &address, 0, nil, &size, &value) == noErr ? value : 0
}

private func appsWithMicrophone() -> [String] {
    let system = AudioObjectID(kAudioObjectSystemObject)
    if #available(macOS 14.2, *) {
        return audioIDs(system, kAudioHardwarePropertyProcessObjectList)
            .filter { audioNumber($0, kAudioProcessPropertyIsRunningInput) != 0 }
            .map { NSRunningApplication(processIdentifier: pid_t(audioNumber($0, kAudioProcessPropertyPID)))?.localizedName ?? "An app" }
    }
    // Older systems only say that a microphone is running, not for whom.
    let running = audioIDs(system, kAudioHardwarePropertyDevices).contains {
        !audioIDs($0, kAudioDevicePropertyStreams, kAudioObjectPropertyScopeInput).isEmpty
            && audioNumber($0, kAudioDevicePropertyDeviceIsRunningSomewhere) != 0
    }
    return running ? ["An app"] : []
}

private func cameraRuns() -> Bool {
    var address = CMIOObjectPropertyAddress(
        mSelector: CMIOObjectPropertySelector(kCMIOHardwarePropertyDevices),
        mScope: CMIOObjectPropertyScope(kCMIOObjectPropertyScopeGlobal),
        mElement: CMIOObjectPropertyElement(kCMIOObjectPropertyElementMain))
    var size: UInt32 = 0, used: UInt32 = 0
    let root = CMIOObjectID(kCMIOObjectSystemObject)
    guard CMIOObjectGetPropertyDataSize(root, &address, 0, nil, &size) == noErr, size > 0 else { return false }
    var ids = [CMIOObjectID](repeating: 0, count: Int(size) / MemoryLayout<CMIOObjectID>.size)
    guard CMIOObjectGetPropertyData(root, &address, 0, nil, size, &used, &ids) == noErr else { return false }
    address.mSelector = CMIOObjectPropertySelector(kCMIODevicePropertyDeviceIsRunningSomewhere)
    return ids.contains { id in
        var running: UInt32 = 0
        return CMIOObjectGetPropertyData(id, &address, 0, nil, 4, &used, &running) == noErr && running != 0
    }
}

/// Does the app in front cover a whole screen, menu bar included? Only sizes are read.
private func coversScreen(_ pid: pid_t) -> Bool {
    let list = CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID) as? [[String: Any]] ?? []
    let windows = list.map { w in (
        mine: w[kCGWindowOwnerPID as String] as? pid_t == pid,
        layer: w[kCGWindowLayer as String] as? Int ?? -1,
        frame: CGRect(dictionaryRepresentation: (w[kCGWindowBounds as String] as? NSDictionary) ?? [:]) ?? .zero
    ) }
    var ids = [CGDirectDisplayID](repeating: 0, count: 16), count: UInt32 = 0
    CGGetActiveDisplayList(16, &ids, &count)
    let menuLayer = Int(CGWindowLevelForKey(.mainMenuWindow))
    return ids.prefix(Int(count)).map(CGDisplayBounds).contains { screen in
        let menuBar = windows.contains { $0.layer == menuLayer && $0.frame.width == screen.width && screen.intersects($0.frame) }
        // 45 points: beside the camera notch a full-screen window starts lower.
        return windows.contains {
            $0.mine && $0.layer >= 0 && (!menuBar || $0.layer > menuLayer) && screen.intersects($0.frame)
                && $0.frame.width >= screen.width && $0.frame.height >= screen.height - 45
        }
    }
}

/// Players, slide shows, calls and games keep the screen from going dark.
private func screenKeptAwake() -> Bool {
    var result: Unmanaged<CFDictionary>?
    guard IOPMCopyAssertionsByProcess(&result) == kIOReturnSuccess,
          let all = result?.takeRetainedValue() as? [NSNumber: [[String: Any]]] else { return false }
    let kinds = ["PreventUserIdleDisplaySleep", "NoDisplaySleepAssertion"]
    return all.values.joined().contains { kinds.contains($0["AssertType"] as? String ?? "") }
}

private func isGame(_ app: NSRunningApplication) -> Bool {
    let kind = app.bundleURL.flatMap(Bundle.init(url:))?.infoDictionary?["LSApplicationCategoryType"] as? String
    return kind?.contains("games") ?? false
}

private struct Raw: Encodable {
    var idle = 0.0, locked = false, mic: [String] = [], camera: [String] = []
    var full = false, awake = false, media = true, show = false
}

@_cdecl("glance_read")
public func read() -> UnsafeMutablePointer<CChar>? {
    var raw = Raw()
    raw.idle = CGEventSource.secondsSinceLastEventType(.combinedSessionState, eventType: CGEventType(rawValue: ~0)!)
    raw.locked = (CGSessionCopyCurrentDictionary() as? [String: Any])?["CGSSessionScreenIsLocked"] as? Bool ?? false
    raw.mic = appsWithMicrophone()
    raw.camera = cameraRuns() ? ["Camera"] : []
    raw.awake = screenKeptAwake()
    if let front = NSWorkspace.shared.frontmostApplication, front.processIdentifier != getpid() {
        raw.full = coversScreen(front.processIdentifier)
        let slides = ["com.apple.iWork.Keynote", "com.microsoft.Powerpoint"].contains(front.bundleIdentifier ?? "")
        raw.show = raw.full && raw.awake && (slides || isGame(front))
    }
    return (try? JSONEncoder().encode(raw)).flatMap { strdup(String(decoding: $0, as: UTF8.self)) }
}

@_cdecl("glance_locale")
public func locale() -> UnsafeMutablePointer<CChar>? { strdup(Locale.current.identifier(.bcp47)) }

/// Seconds, sleep included.
@_cdecl("glance_uptime")
public func uptime() -> Double { Double(clock_gettime_nsec_np(CLOCK_MONOTONIC)) / 1e9 }

/// 1 switches it on, 0 off, -1 only asks.
@_cdecl("glance_login")
public func login(_ set: Int32) -> Bool {
    if set == 1 { try? SMAppService.mainApp.register() }
    if set == 0 { try? SMAppService.mainApp.unregister() }
    return SMAppService.mainApp.status == .enabled
}

@_cdecl("glance_sound")
public func sound(_ bytes: UnsafeRawPointer, _ count: Int) {
    let data = Data(bytes: bytes, count: count)
    DispatchQueue.main.async { NSSound(data: data)?.play() }
}

// MARK: - The glow

private func colour(_ rgb: UInt32, _ alpha: CGFloat = 1) -> CGColor {
    CGColor(srgbRed: CGFloat(rgb >> 16 & 255) / 255, green: CGFloat(rgb >> 8 & 255) / 255, blue: CGFloat(rgb & 255) / 255, alpha: alpha)
}

private final class GlowView: NSView {
    var rgb: UInt32 = 0
    override func draw(_ dirtyRect: NSRect) {
        guard let c = NSGraphicsContext.current?.cgContext else { return }
        let steps = (0...12).map { CGFloat($0) / 12 }
        guard let fade = CGGradient(colorsSpace: CGColorSpace(name: CGColorSpace.sRGB),
                                    colors: steps.map { colour(rgb, (1 - $0) * (1 - $0)) } as CFArray, locations: steps) else { return }
        let (w, h) = (bounds.width, bounds.height)
        let d = min(w, h) * 0.14
        for (from, to) in [(CGPoint(x: 0, y: 0), CGPoint(x: d, y: 0)), (CGPoint(x: w, y: 0), CGPoint(x: w - d, y: 0)),
                           (CGPoint(x: 0, y: 0), CGPoint(x: 0, y: d)), (CGPoint(x: 0, y: h), CGPoint(x: 0, y: h - d))] {
            c.drawLinearGradient(fade, start: from, end: to, options: [])
        }
    }
}

private final class QuietPanel: NSPanel {
    override var canBecomeKey: Bool { false }
    override var canBecomeMain: Bool { false }
}

/// A window above everything that never takes the keyboard.
private func quietPanel(_ frame: NSRect, clicks: Bool) -> NSPanel {
    let p = QuietPanel(contentRect: frame, styleMask: [.borderless, .nonactivatingPanel], backing: .buffered, defer: false)
    p.setFrame(frame, display: false)
    p.level = clicks ? NSWindow.Level(NSWindow.Level.screenSaver.rawValue + 1) : .screenSaver
    p.collectionBehavior = [.canJoinAllSpaces, .fullScreenAuxiliary, .stationary, .ignoresCycle]
    p.ignoresMouseEvents = !clicks
    p.isOpaque = false
    p.backgroundColor = .clear
    p.hasShadow = clicks
    p.hidesOnDeactivate = false
    p.isReleasedWhenClosed = false
    #if !DEBUG
    p.sharingType = .none // not in recordings and shared screens, where the system still honours it
    #endif
    return p
}

private var glows: [NSPanel] = []
private var glowColour: UInt32 = 0
private var glowOrder = 0

@_cdecl("glance_glow")
public func glow(_ alpha: Float, _ rgb: UInt32, _ ms: UInt32) {
    DispatchQueue.main.async {
        glowOrder += 1
        let order = glowOrder
        let screens = NSScreen.screens.map(\.frame)
        if alpha > 0 && (glowColour != rgb || glows.map(\.frame) != screens) {
            let before = glows.first?.alphaValue ?? 0
            glows.forEach { $0.close() }
            glows = screens.map { frame in
                let p = quietPanel(frame, clicks: false)
                let view = GlowView()
                view.rgb = rgb
                p.contentView = view
                p.alphaValue = before
                p.orderFrontRegardless()
                return p
            }
            glowColour = rgb
        }
        NSAnimationContext.runAnimationGroup({ context in
            context.duration = Double(ms) / 1000
            context.timingFunction = CAMediaTimingFunction(name: .linear)
            glows.forEach { $0.animator().alphaValue = CGFloat(alpha) }
        }, completionHandler: {
            if alpha == 0 && order == glowOrder {
                glows.forEach { $0.close() }
                glows = []
            }
        })
    }
}

/// The screen with the pointer.
private func pointerScreen() -> NSScreen? {
    NSScreen.screens.first { NSMouseInRect(NSEvent.mouseLocation, $0.frame, false) } ?? NSScreen.main
}

/// One lid: it appears, closes and is gone, in under a second.
@_cdecl("glance_blink")
public func blink(_ rgb: UInt32) {
    DispatchQueue.main.async {
        guard let area = pointerScreen()?.visibleFrame else { return }
        let p = quietPanel(NSRect(x: area.midX - 58, y: area.minY + 6, width: 116, height: 32), clicks: false)
        let line = CAShapeLayer()
        let path = CGMutablePath()
        path.move(to: CGPoint(x: 4, y: 0))
        path.addCurve(to: CGPoint(x: 112, y: 0), control1: CGPoint(x: 24, y: 24), control2: CGPoint(x: 92, y: 24))
        line.path = path
        line.position = CGPoint(x: 0, y: 5)
        line.strokeColor = colour(rgb)
        line.fillColor = nil
        line.lineWidth = 3
        line.lineCap = .round
        line.opacity = 0
        let view = NSView()
        view.wantsLayer = true
        p.contentView = view
        view.layer?.addSublayer(line)

        let seen = CAKeyframeAnimation(keyPath: "opacity")
        (seen.values, seen.keyTimes, seen.duration) = ([0, 0.75, 0.75, 0], [0, 0.24, 0.67, 1], 0.9)
        line.add(seen, forKey: "seen")
        if !NSWorkspace.shared.accessibilityDisplayShouldReduceMotion {
            let close = CAKeyframeAnimation(keyPath: "transform.scale.y")
            (close.values, close.keyTimes, close.duration) = ([1, 1, 0.08, 0.08], [0, 0.24, 0.67, 1], 0.9)
            line.add(close, forKey: "close")
        }
        p.orderFrontRegardless()
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.9) { p.close() }
    }
}

// MARK: - The card and the panel

private func roundCorners(_ window: NSWindow) {
    window.isOpaque = false
    window.backgroundColor = .clear
    window.hasShadow = true
    window.contentView?.wantsLayer = true
    window.contentView?.layer?.cornerRadius = 20
    window.contentView?.layer?.cornerCurve = .continuous
    window.contentView?.layer?.masksToBounds = true
}

private var card: NSPanel?

/// Clicking a normal window would bring Glance to the front. So what the card shows moves into a panel that never does.
@_cdecl("glance_card")
public func placeCard(_ pointer: UnsafeMutableRawPointer, _ width: Double, _ height: Double) {
    let window = Unmanaged<NSWindow>.fromOpaque(pointer).takeUnretainedValue()
    DispatchQueue.main.async {
        guard let area = pointerScreen()?.visibleFrame else { return }
        let frame = NSRect(x: area.midX - width / 2, y: area.minY + 24, width: width, height: height)
        if card == nil, let content = window.contentView {
            let p = quietPanel(frame, clicks: true)
            window.contentView = NSView()
            p.contentView = content
            roundCorners(p)
            card = p
        }
        card?.setFrame(frame, display: true)
        card?.invalidateShadow()
        card?.orderFrontRegardless()
    }
}

@_cdecl("glance_close_card")
public func closeCard() {
    DispatchQueue.main.async {
        card?.contentView = NSView()
        card?.close()
        card = nil
    }
}

@_cdecl("glance_round")
public func round(_ pointer: UnsafeMutableRawPointer) {
    let window = Unmanaged<NSWindow>.fromOpaque(pointer).takeUnretainedValue()
    DispatchQueue.main.async { roundCorners(window) }
}

// Phase 0 test app for the Mac. Not the product: it only answers the questions in docs/prd.md, section 10.
// It runs in Apple's sandbox, like an app from the Mac App Store, and asks for no permission.
// It never reads keys, window titles or the picture on the screen.
//
//   (no option)    a small window with the steps to try
//   --self-test    shows the glow for a moment, prints what it can see, and quits

import AppKit
import CoreAudio
import CoreMediaIO
import IOKit.pwr_mgt

// MARK: - What Glance would notice

func audioIDs(_ object: AudioObjectID, _ selector: AudioObjectPropertySelector,
              _ scope: AudioObjectPropertyScope = kAudioObjectPropertyScopeGlobal) -> [AudioObjectID]? {
    var address = AudioObjectPropertyAddress(mSelector: selector, mScope: scope, mElement: kAudioObjectPropertyElementMain)
    var size: UInt32 = 0
    guard AudioObjectGetPropertyDataSize(object, &address, 0, nil, &size) == noErr else { return nil }
    var ids = [AudioObjectID](repeating: 0, count: Int(size) / MemoryLayout<AudioObjectID>.size)
    if ids.isEmpty { return [] }
    return AudioObjectGetPropertyData(object, &address, 0, nil, &size, &ids) == noErr ? ids : nil
}

func audioFlag(_ object: AudioObjectID, _ selector: AudioObjectPropertySelector) -> Bool? {
    var address = AudioObjectPropertyAddress(mSelector: selector, mScope: kAudioObjectPropertyScopeGlobal, mElement: kAudioObjectPropertyElementMain)
    var value: UInt32 = 0
    var size = UInt32(MemoryLayout<UInt32>.size)
    return AudioObjectGetPropertyData(object, &address, 0, nil, &size, &value) == noErr ? value != 0 : nil
}

let system = AudioObjectID(kAudioObjectSystemObject)

/// Way 1: is any device with a microphone running? Headphones that also have a microphone can fool this one.
func microphoneByDevice() -> Bool? {
    guard let devices = audioIDs(system, kAudioHardwarePropertyDevices) else { return nil }
    let inputs = devices.filter { !(audioIDs($0, kAudioDevicePropertyStreams, kAudioObjectPropertyScopeInput) ?? []).isEmpty }
    return inputs.contains { audioFlag($0, kAudioDevicePropertyDeviceIsRunningSomewhere) == true }
}

/// Way 2: is any app recording? More exact.
func microphoneByApp() -> Bool? {
    guard #available(macOS 14.2, *), let apps = audioIDs(system, kAudioHardwarePropertyProcessObjectList) else { return nil }
    return apps.contains { audioFlag($0, kAudioProcessPropertyIsRunningInput) == true }
}

func camera() -> Bool? {
    let all = CMIOObjectPropertyScope(kCMIOObjectPropertyScopeGlobal)
    let main = CMIOObjectPropertyElement(kCMIOObjectPropertyElementMain)
    var address = CMIOObjectPropertyAddress(mSelector: CMIOObjectPropertySelector(kCMIOHardwarePropertyDevices), mScope: all, mElement: main)
    var size: UInt32 = 0, used: UInt32 = 0
    let root = CMIOObjectID(kCMIOObjectSystemObject)
    guard CMIOObjectGetPropertyDataSize(root, &address, 0, nil, &size) == noErr else { return nil }
    var ids = [CMIOObjectID](repeating: 0, count: Int(size) / MemoryLayout<CMIOObjectID>.size)
    if ids.isEmpty { return false }
    guard CMIOObjectGetPropertyData(root, &address, 0, nil, size, &used, &ids) == noErr else { return nil }
    address.mSelector = CMIOObjectPropertySelector(kCMIODevicePropertyDeviceIsRunningSomewhere)
    return ids.contains { id in
        var running: UInt32 = 0
        return CMIOObjectGetPropertyData(id, &address, 0, nil, 4, &used, &running) == noErr && running != 0
    }
}

/// Does another app have a window as large as a screen, with the menu bar gone? Only sizes are read.
func fullScreen() -> Bool? {
    guard let list = CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID) as? [[String: Any]] else { return nil }
    let me = Int(ProcessInfo.processInfo.processIdentifier)
    func size(_ w: [String: Any]) -> CGSize {
        CGRect(dictionaryRepresentation: (w[kCGWindowBounds as String] as? NSDictionary) ?? [:])?.size ?? .zero
    }
    func layer(_ w: [String: Any]) -> Int { w[kCGWindowLayer as String] as? Int ?? -1 }
    let menuLayer = Int(CGWindowLevelForKey(.mainMenuWindow))
    return NSScreen.screens.contains { screen in
        let full = screen.frame.size
        let menuBar = list.contains { layer($0) == menuLayer && size($0).width == full.width }
        return !menuBar && list.contains {
            layer($0) == 0 && $0[kCGWindowOwnerPID as String] as? Int != me
                && size($0).width == full.width && size($0).height >= full.height - screen.safeAreaInsets.top - 1
        }
    }
}

/// Does an app keep the screen awake? Players and calls do that.
func screenKeptAwake() -> Bool? {
    var result: Unmanaged<CFDictionary>?
    guard IOPMCopyAssertionsByProcess(&result) == kIOReturnSuccess,
          let all = result?.takeRetainedValue() as? [NSNumber: [[String: Any]]] else { return nil }
    let kinds = ["PreventUserIdleDisplaySleep", "NoDisplaySleepAssertion"]
    return all.values.joined().contains { kinds.contains($0["AssertType"] as? String ?? "") }
}

func locked() -> Bool? {
    guard let session = CGSessionCopyCurrentDictionary() as? [String: Any] else { return nil }
    return session["CGSSessionScreenIsLocked"] as? Bool ?? false
}

func idleSeconds() -> Double {
    CGEventSource.secondsSinceLastEventType(.combinedSessionState, eventType: CGEventType(rawValue: ~0)!)
}

func memoryMB() -> Double {
    var info = task_vm_info_data_t()
    var count = mach_msg_type_number_t(MemoryLayout<task_vm_info_data_t>.size / MemoryLayout<integer_t>.size)
    let ok = withUnsafeMutablePointer(to: &info) {
        $0.withMemoryRebound(to: integer_t.self, capacity: Int(count)) {
            task_info(mach_task_self_, task_flavor_t(TASK_VM_INFO), $0, &count)
        }
    }
    return ok == KERN_SUCCESS ? Double(info.phys_footprint) / 1_048_576 : -1
}

let sandboxed = ProcessInfo.processInfo.environment["APP_SANDBOX_CONTAINER_ID"] != nil
let signals: [(name: String, read: () -> Bool?)] = [
    ("Microphone in use, by app", microphoneByApp),
    ("Microphone in use, by device", microphoneByDevice),
    ("Camera in use", camera),
    ("Another app in full screen", fullScreen),
    ("Screen kept awake (film, call)", screenKeptAwake),
    ("Screen locked", locked),
]

// MARK: - The glow

final class GlowView: NSView {
    override func draw(_ dirtyRect: NSRect) {
        guard let c = NSGraphicsContext.current?.cgContext else { return }
        let apricot = NSColor(srgbRed: 0.949, green: 0.639, blue: 0.396, alpha: 1)
        let colours = [apricot.withAlphaComponent(0.6).cgColor, apricot.withAlphaComponent(0.15).cgColor, apricot.withAlphaComponent(0).cgColor]
        guard let fade = CGGradient(colorsSpace: CGColorSpace(name: CGColorSpace.sRGB), colors: colours as CFArray, locations: [0, 0.5, 1]) else { return }
        let d = min(bounds.width, bounds.height) * 0.12
        let (w, h) = (bounds.width, bounds.height)
        for (from, to) in [(CGPoint(x: 0, y: 0), CGPoint(x: d, y: 0)), (CGPoint(x: w, y: 0), CGPoint(x: w - d, y: 0)),
                           (CGPoint(x: 0, y: 0), CGPoint(x: 0, y: d)), (CGPoint(x: 0, y: h), CGPoint(x: 0, y: h - d))] {
            c.drawLinearGradient(fade, start: from, end: to, options: [])
        }
    }
}

func makeGlow(_ screen: NSScreen) -> NSPanel {
    let p = NSPanel(contentRect: screen.frame, styleMask: [.borderless, .nonactivatingPanel], backing: .buffered, defer: false)
    p.setFrame(screen.frame, display: false)
    p.level = .screenSaver
    p.collectionBehavior = [.canJoinAllSpaces, .fullScreenAuxiliary, .stationary, .ignoresCycle]
    p.ignoresMouseEvents = true
    p.isOpaque = false
    p.backgroundColor = .clear
    p.hasShadow = false
    p.hidesOnDeactivate = false
    p.isReleasedWhenClosed = false
    p.contentView = GlowView()
    p.alphaValue = 0
    return p
}

// MARK: - The window with the steps

final class Probe: NSObject, NSApplicationDelegate {
    let selfTest = CommandLine.arguments.contains("--self-test")
    var glows: [NSPanel] = []
    var window: NSWindow!
    var statusItem: NSStatusItem!
    let list = NSTextField(wrappingLabelWithString: "")
    let clickButton = NSButton(title: "Count my click", target: nil, action: nil)
    var clicks = 0
    var glowSeconds = 0, glowOverFullScreen = 0
    var seen: [Int: Int] = [:]          // signal number: seconds seen as "yes"
    var longestIdle = 0.0
    var notes: [String] = []

    func applicationDidFinishLaunching(_ n: Notification) {
        if selfTest { runSelfTest(); return }
        buildWindow()
        statusItem = NSStatusBar.system.statusItem(withLength: NSStatusItem.variableLength)
        statusItem.button?.title = "Glance test"
        statusItem.button?.target = self
        statusItem.button?.action = #selector(front)
        Timer.scheduledTimer(withTimeInterval: 1, repeats: true) { _ in self.tick() }
        tick()
    }

    func applicationShouldTerminateAfterLastWindowClosed(_ a: NSApplication) -> Bool { !selfTest }

    @objc func front() { window.makeKeyAndOrderFront(nil); NSApp.activate(ignoringOtherApps: true) }

    func buildWindow() {
        let steps = NSTextField(wrappingLabelWithString: """
        1.  Press "Show the glow". While it glows, press "Count my click".
        2.  Press "Show the glow" again and go to an app in full screen within 5 seconds. Do you see the glow there?
        3.  Start a call, for example FaceTime, for about 10 seconds. End it.
        4.  Play a film in full screen for about 10 seconds.
        5.  Take your hands off for 10 seconds. Lock the screen and unlock it.
        6.  Press "Copy the results" and send them to Claude.
        """)
        list.font = .monospacedSystemFont(ofSize: 12, weight: .regular)
        let show = NSButton(title: "Show the glow in 5 seconds", target: self, action: #selector(glowSoon))
        let copy = NSButton(title: "Copy the results", target: self, action: #selector(copyResults))
        clickButton.target = self
        clickButton.action = #selector(countClick)
        let buttons = NSStackView(views: [show, clickButton, copy])
        let stack = NSStackView(views: [steps, buttons, list])
        stack.orientation = .vertical
        stack.alignment = .leading
        stack.spacing = 16
        stack.edgeInsets = NSEdgeInsets(top: 20, left: 20, bottom: 20, right: 20)
        window = NSWindow(contentRect: NSRect(x: 0, y: 0, width: 620, height: 460), styleMask: [.titled, .closable, .miniaturizable], backing: .buffered, defer: false)
        window.title = "Stack'd Glance: phase 0 test"
        window.contentView = stack
        window.isReleasedWhenClosed = false
        window.center()
        front()
    }

    func tick() {
        let now = signals.map { $0.read() }
        for (i, value) in now.enumerated() where value == true { seen[i, default: 0] += 1 }
        longestIdle = max(longestIdle, idleSeconds())
        if glows.contains(where: { $0.occlusionState.contains(.visible) && $0.alphaValue > 0.5 }) {
            glowSeconds += 1
            if now[3] == true { glowOverFullScreen += 1 }
        }
        list.stringValue = results(now)
    }

    func results(_ now: [Bool?]) -> String {
        func pad(_ s: String) -> String { s.padding(toLength: 32, withPad: " ", startingAt: 0) }
        var lines = [pad("") + "now        seen so far"]
        for (i, s) in signals.enumerated() {
            let word = now[i].map { $0 ? "yes" : "no" } ?? "no answer"
            lines.append(pad(s.name) + word.padding(toLength: 11, withPad: " ", startingAt: 0) + "\(seen[i] ?? 0) s")
        }
        lines.append(pad("Hands off") + "\(Int(idleSeconds())) s".padding(toLength: 11, withPad: " ", startingAt: 0) + "longest \(Int(longestIdle)) s")
        lines.append(pad("Glow on screen") + "\(glowSeconds) s, over a full-screen app \(glowOverFullScreen) s")
        lines.append(pad("Clicks through the glow") + "\(clicks)")
        lines.append(pad("Memory") + String(format: "%.0f MB", memoryMB()))
        lines.append(pad("System") + "\(ProcessInfo.processInfo.operatingSystemVersionString), sandbox \(sandboxed ? "on" : "OFF"), screens \(NSScreen.screens.count)")
        return lines.joined(separator: "\n")
    }

    @objc func glowSoon() { DispatchQueue.main.asyncAfter(deadline: .now() + 5) { self.showGlow(seconds: 10) } }

    func showGlow(seconds: Double) {
        guard glows.isEmpty else { return }
        glows = NSScreen.screens.map(makeGlow)
        glows.forEach { $0.orderFrontRegardless() }
        fade(to: 1) {}
        DispatchQueue.main.asyncAfter(deadline: .now() + seconds) {
            self.fade(to: 0) { self.glows.forEach { $0.close() }; self.glows = [] }
        }
    }

    func fade(to value: CGFloat, then: @escaping () -> Void) {
        NSAnimationContext.runAnimationGroup({ context in
            context.duration = 0.8
            glows.forEach { $0.animator().alphaValue = value }
        }, completionHandler: then)
    }

    @objc func countClick() { if !glows.isEmpty { clicks += 1; tick() } }

    @objc func copyResults() {
        NSPasteboard.general.clearContents()
        NSPasteboard.general.setString(results(signals.map { $0.read() }), forType: .string)
    }

    // MARK: Self-test, for GitHub's computers

    func runSelfTest() {
        var failed = false
        func check(_ name: String, _ ok: Bool, _ detail: String = "") {
            print("\(ok ? "yes" : "NO ")  \(name)  \(detail)")
            if !ok { failed = true }
        }
        check("runs in the sandbox", sandboxed)
        for s in signals {
            let value = s.read()
            check("may ask: \(s.name)", value != nil, value.map { "answer: \($0 ? "yes" : "no")" } ?? "no answer")
        }
        check("may ask: time since the last input", idleSeconds() >= 0, "\(Int(idleSeconds())) s")
        print("     memory at the start: \(Int(memoryMB())) MB")
        showGlow(seconds: 4)
        DispatchQueue.main.asyncAfter(deadline: .now() + 2.5) {
            let me = Int(ProcessInfo.processInfo.processIdentifier)
            let all = CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID) as? [[String: Any]] ?? []
            let mine = all.filter { $0[kCGWindowOwnerPID as String] as? Int == me }
            check("one glow on every screen", mine.count == NSScreen.screens.count, "\(mine.count) of \(NSScreen.screens.count)")
            check("above everything else", (all.first?[kCGWindowOwnerPID as String] as? Int) == me || mine.first?[kCGWindowLayer as String] as? Int == 1000,
                  "level \(mine.first?[kCGWindowLayer as String] ?? "none")")
            check("lets clicks through", self.glows.allSatisfy { $0.ignoresMouseEvents })
            check("does not take the keyboard", self.glows.allSatisfy { !$0.isKeyWindow })
            print("     memory with the glow: \(Int(memoryMB())) MB")
        }
        DispatchQueue.main.asyncAfter(deadline: .now() + 7) {
            print("     memory after the glow: \(Int(memoryMB())) MB")
            exit(failed ? 1 : 0)
        }
    }
}

setvbuf(stdout, nil, _IONBF, 0)
let app = NSApplication.shared
let probe = Probe()
app.delegate = probe
app.setActivationPolicy(.accessory)
app.run()

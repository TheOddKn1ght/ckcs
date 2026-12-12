import AppKit
import Carbon
import CoreGraphics

struct KeyTransitions {
    private var held: Set<UInt16> = []

    mutating func clear() {
        held.removeAll(keepingCapacity: true)
    }

    mutating func handle(
        _ type: CGEventType,
        key: UInt16,
        flags: CGEventFlags = [],
        repeating: Bool = false,
        emit: (Sample) -> Void
    ) {
        let down: Bool
        switch type {
        case .keyDown:
            guard !repeating else { return }
            down = true
        case .keyUp:
            down = false
        case .flagsChanged:
            if key == kVK_CapsLock {
                emit(Self.press(for: key))
                emit(Self.release(for: key))
                return
            }
            guard let modifier = Self.modifiers[key] else { return }
            down = modifier.isDown(flags, wasDown: held.contains(key))
        default:
            return
        }

        if down {
            if held.insert(key).inserted {
                emit(Self.press(for: key))
            }
        } else if held.remove(key) != nil {
            emit(Self.release(for: key))
        }
    }

    private static func press(for key: UInt16) -> Sample {
        switch key {
        case UInt16(kVK_Space): return .spacePress
        case UInt16(kVK_Return), UInt16(kVK_ANSI_KeypadEnter): return .enterPress
        case UInt16(kVK_Delete): return .backspacePress
        default: return .genericPress(Int.random(in: 0..<5))
        }
    }

    private static func release(for key: UInt16) -> Sample {
        switch key {
        case UInt16(kVK_Space): return .spaceRelease
        case UInt16(kVK_Return), UInt16(kVK_ANSI_KeypadEnter): return .enterRelease
        case UInt16(kVK_Delete): return .backspaceRelease
        default: return .genericRelease
        }
    }

    private struct Modifier {
        let group: CGEventFlags
        let side: UInt64
        let otherSide: UInt64

        func isDown(_ flags: CGEventFlags, wasDown: Bool) -> Bool {
            guard flags.contains(group) else { return false }
            guard side != 0 else { return true }
            if flags.rawValue & (side | otherSide) == 0 { return !wasDown }
            return flags.rawValue & side != 0
        }
    }

    // Core Graphics preserves the side-specific NX_DEVICE*KEYMASK bits in hardware events.
    private static let modifiers: [UInt16: Modifier] = [
        UInt16(kVK_Shift): Modifier(group: .maskShift, side: 0x02, otherSide: 0x04),
        UInt16(kVK_RightShift): Modifier(group: .maskShift, side: 0x04, otherSide: 0x02),
        UInt16(kVK_Control): Modifier(group: .maskControl, side: 0x01, otherSide: 0x2000),
        UInt16(kVK_RightControl): Modifier(group: .maskControl, side: 0x2000, otherSide: 0x01),
        UInt16(kVK_Option): Modifier(group: .maskAlternate, side: 0x20, otherSide: 0x40),
        UInt16(kVK_RightOption): Modifier(group: .maskAlternate, side: 0x40, otherSide: 0x20),
        UInt16(kVK_Command): Modifier(group: .maskCommand, side: 0x08, otherSide: 0x10),
        UInt16(kVK_RightCommand): Modifier(group: .maskCommand, side: 0x10, otherSide: 0x08),
        UInt16(kVK_Function): Modifier(group: .maskSecondaryFn, side: 0, otherSide: 0)
    ]
}

@MainActor
final class KeyboardMonitor: NSObject {
    enum Status {
        case inactive, needsPermission, unavailable, protectedInput, ready
    }

    private let onSound: (Sample) -> Void
    private let onReset: () -> Void
    private(set) var status = Status.inactive
    private var isEnabled = false
    private var isAwake = true
    private var isSessionActive = true
    private var timer: Timer?
    private var tap: CFMachPort?
    private var source: CFRunLoopSource?
    private var transitions = KeyTransitions()

    init(onSound: @escaping (Sample) -> Void, onReset: @escaping () -> Void) {
        self.onSound = onSound
        self.onReset = onReset
        super.init()
        let center = NSWorkspace.shared.notificationCenter
        center.addObserver(self, selector: #selector(willSleep), name: NSWorkspace.willSleepNotification, object: nil)
        center.addObserver(self, selector: #selector(didWake), name: NSWorkspace.didWakeNotification, object: nil)
        center.addObserver(self, selector: #selector(sessionChanged(_:)), name: NSWorkspace.sessionDidResignActiveNotification, object: nil)
        center.addObserver(self, selector: #selector(sessionChanged(_:)), name: NSWorkspace.sessionDidBecomeActiveNotification, object: nil)
    }

    func setEnabled(_ enabled: Bool) {
        guard isEnabled != enabled else { return }
        isEnabled = enabled
        if enabled {
            let poll = Timer(timeInterval: 1, target: self, selector: #selector(refresh), userInfo: nil, repeats: true)
            poll.tolerance = 0.2
            RunLoop.main.add(poll, forMode: .common)
            timer = poll
        } else {
            timer?.invalidate()
            timer = nil
        }
        refresh()
    }

    func reset() {
        transitions.clear()
        onReset()
    }

    @objc func refresh() {
        guard isEnabled && isAwake && isSessionActive else {
            removeTap()
            setStatus(.inactive)
            return
        }
        guard CGPreflightListenEventAccess() else {
            removeTap()
            setStatus(.needsPermission)
            return
        }
        guard !IsSecureEventInputEnabled() else {
            setStatus(.protectedInput)
            return
        }

        if let tap, CFMachPortIsValid(tap), CGEvent.tapIsEnabled(tap: tap) {
            setStatus(.ready)
            return
        }

        removeTap()
        let events: [CGEventType] = [.keyDown, .keyUp, .flagsChanged]
        let mask = events.reduce(CGEventMask(0)) { $0 | (1 << $1.rawValue) }
        guard let port = CGEvent.tapCreate(
            tap: .cgSessionEventTap,
            place: .headInsertEventTap,
            options: .listenOnly,
            eventsOfInterest: mask,
            callback: { _, type, event, context in
                if let context {
                    let monitor = Unmanaged<KeyboardMonitor>.fromOpaque(context).takeUnretainedValue()
                    MainActor.assumeIsolated {
                        monitor.receive(type, event: event)
                    }
                }
                return Unmanaged.passUnretained(event)
            },
            userInfo: Unmanaged.passUnretained(self).toOpaque()
        ) else {
            setStatus(.unavailable)
            return
        }

        guard let runLoopSource = CFMachPortCreateRunLoopSource(nil, port, 0) else {
            CFMachPortInvalidate(port)
            setStatus(.unavailable)
            return
        }

        tap = port
        source = runLoopSource
        CFRunLoopAddSource(CFRunLoopGetMain(), runLoopSource, .commonModes)
        CGEvent.tapEnable(tap: port, enable: true)
        setStatus(.ready)
    }

    private func receive(_ type: CGEventType, event: CGEvent) {
        if type == .tapDisabledByTimeout || type == .tapDisabledByUserInput {
            reset()
            if let tap { CGEvent.tapEnable(tap: tap, enable: true) }
            return
        }

        guard isEnabled && isAwake && isSessionActive else { return }
        guard !IsSecureEventInputEnabled() else {
            setStatus(.protectedInput)
            return
        }
        setStatus(.ready)

        let code = event.getIntegerValueField(.keyboardEventKeycode)
        guard (0..<256).contains(code) else { return }
        transitions.handle(
            type, key: UInt16(code), flags: event.flags,
            repeating: event.getIntegerValueField(.keyboardEventAutorepeat) != 0, emit: onSound
        )
    }

    private func setStatus(_ status: Status) {
        guard self.status != status else { return }
        self.status = status
        if status != .ready { reset() }
    }

    private func removeTap() {
        if let source { CFRunLoopRemoveSource(CFRunLoopGetMain(), source, .commonModes) }
        if let tap {
            CGEvent.tapEnable(tap: tap, enable: false)
            CFMachPortInvalidate(tap)
            reset()
        }
        source = nil
        tap = nil
    }

    @objc private func willSleep() {
        isAwake = false
        refresh()
    }

    @objc private func didWake() {
        isAwake = true
        refresh()
    }

    @objc private func sessionChanged(_ notification: Notification) {
        isSessionActive = notification.name == NSWorkspace.sessionDidBecomeActiveNotification
        refresh()
    }
}

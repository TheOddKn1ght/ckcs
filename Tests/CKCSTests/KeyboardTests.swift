import Carbon
import CoreGraphics
import Testing
@testable import CKCS

@Test func separatesOverlappingKeysAndIgnoresAutoRepeat() {
    var keys = KeyTransitions()
    var sounds: [Sample] = []
    let add: (Sample) -> Void = { sounds.append($0) }
    let space = UInt16(kVK_Space)
    let enter = UInt16(kVK_ANSI_KeypadEnter)
    let delete = UInt16(kVK_Delete)

    keys.handle(.keyUp, key: space, emit: add)
    keys.handle(.keyDown, key: space, emit: add)
    keys.handle(.keyDown, key: space, repeating: true, emit: add)
    keys.handle(.keyDown, key: space, emit: add)
    keys.handle(.keyDown, key: enter, emit: add)
    keys.handle(.keyDown, key: delete, emit: add)
    keys.handle(.keyUp, key: enter, emit: add)
    keys.handle(.keyUp, key: space, emit: add)
    keys.clear()
    keys.handle(.keyDown, key: delete, repeating: true, emit: add)
    keys.handle(.keyUp, key: delete, emit: add)

    #expect(sounds == [.spacePress, .enterPress, .backspacePress, .enterRelease, .spaceRelease])
}

@Test func handlesBothShiftKeysAndCapsLock() {
    var keys = KeyTransitions()
    var sounds: [Sample] = []
    let add: (Sample) -> Void = { sounds.append($0) }
    let shift = CGEventFlags.maskShift.rawValue
    let left = UInt16(kVK_Shift)
    let right = UInt16(kVK_RightShift)

    keys.handle(.flagsChanged, key: left, flags: CGEventFlags(rawValue: shift | 0x02), emit: add)
    keys.handle(.flagsChanged, key: right, flags: CGEventFlags(rawValue: shift | 0x06), emit: add)
    keys.handle(.flagsChanged, key: left, flags: CGEventFlags(rawValue: shift | 0x04), emit: add)
    keys.handle(.flagsChanged, key: right, emit: add)
    keys.handle(.flagsChanged, key: UInt16(kVK_CapsLock), flags: .maskAlphaShift, emit: add)

    #expect(sounds.count == 6)
    #expect(sounds.suffix(4).filter { $0 == .genericRelease }.count == 3)
}

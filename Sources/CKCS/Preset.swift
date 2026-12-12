enum Preset: String, CaseIterable, Codable {
    case clicky, tactile, deep, cream, topre, buckling, alpaca
    case blueAlps = "bluealps"
    case redInk = "redink"
    case mxBlack = "mxblack"
    case mxBrown = "mxbrown"
    case turquoise
    case mxBlue = "mxblue"
    case linearRed = "linearred"
    case clickyBlue = "clickyblue"
    case condenser
    case mxClear = "mxclear"
    case mxRed = "mxred"
    case gateronBlack = "gateronblack"
    case kc1000, desk
    case thock, dampened, crisp, marble, vintage, lubed, pebble, typewriter, pop, boom
    case chalk, bubble, cushion, terminal, butter, tile, retro, chirp, spark, stomp
    case clack, silent, velvet, aqua, chunky

    var title: String {
        switch self {
        case .blueAlps: "Blue Alps"
        case .redInk: "Red Ink"
        case .mxBlack: "MX Black"
        case .mxBrown: "MX Brown"
        case .turquoise: "Tealios"
        case .mxBlue: "MX Blue"
        case .linearRed: "Linear Red"
        case .clickyBlue: "Clicky Blue"
        case .mxClear: "MX Clear"
        case .mxRed: "MX Red"
        case .gateronBlack: "Gateron Black"
        case .kc1000: "Office"
        default: rawValue.capitalized
        }
    }

    var isVariation: Bool { variation != nil }

    var variation: SoundVariation? {
        switch self {
        case .thock: .init(.deep, pitch: 0.84, lowPass: 2600)
        case .dampened: .init(.tactile, pitch: 0.96, lowPass: 1500, gain: 0.8)
        case .crisp: .init(.mxBlue, pitch: 1.14, highPass: 900, gain: 0.9)
        case .marble: .init(.cream, pitch: 1.22, highPass: 500, gain: 0.9)
        case .vintage: .init(.buckling, pitch: 0.9, lowPass: 3200, highPass: 180)
        case .lubed: .init(.redInk, pitch: 0.88, lowPass: 2200, gain: 0.85)
        case .pebble: .init(.clicky, pitch: 1.18, highPass: 600, gain: 0.85)
        case .typewriter: .init(.clicky, pitch: 0.82, lowPass: 3000, highPass: 250)
        case .pop: .init(.tactile, pitch: 1.12, highPass: 350, gain: 0.9)
        case .boom: .init(.deep, pitch: 0.72, lowPass: 1800)
        case .chalk: .init(.cream, pitch: 0.9, lowPass: 2800, highPass: 200, gain: 0.9)
        case .bubble: .init(.topre, pitch: 1.15, highPass: 300, gain: 0.9)
        case .cushion: .init(.topre, pitch: 0.86, lowPass: 1800, gain: 0.85)
        case .terminal: .init(.buckling, pitch: 1.08, highPass: 400, gain: 0.95)
        case .butter: .init(.alpaca, pitch: 0.9, lowPass: 2400, gain: 0.9)
        case .tile: .init(.alpaca, pitch: 1.25, highPass: 700, gain: 0.85)
        case .retro: .init(.blueAlps, pitch: 0.9, lowPass: 3000, highPass: 150)
        case .chirp: .init(.blueAlps, pitch: 1.15, highPass: 800, gain: 0.85)
        case .spark: .init(.redInk, pitch: 1.16, highPass: 500, gain: 0.9)
        case .stomp: .init(.mxBlack, pitch: 0.8, lowPass: 2400)
        case .clack: .init(.mxBlack, pitch: 1.12, highPass: 400, gain: 0.9)
        case .silent: .init(.mxBrown, pitch: 0.97, lowPass: 1100, gain: 0.65)
        case .velvet: .init(.turquoise, pitch: 0.92, lowPass: 1600, gain: 0.8)
        case .aqua: .init(.turquoise, pitch: 1.14, highPass: 450, gain: 0.9)
        case .chunky: .init(.mxBlue, pitch: 0.85, lowPass: 2800)
        default: nil
        }
    }
}

struct SoundVariation {
    let source: Preset
    let pitch: Double
    let lowPass: Float
    let highPass: Float
    let gain: Float

    init(_ source: Preset, pitch: Double, lowPass: Float = 0, highPass: Float = 0, gain: Float = 1) {
        self.source = source
        self.pitch = pitch
        self.lowPass = lowPass
        self.highPass = highPass
        self.gain = gain
    }
}

enum Sample: Int, CaseIterable {
    case generic0, generic1, generic2, generic3, generic4
    case spacePress, enterPress, backspacePress
    case genericRelease, spaceRelease, enterRelease, backspaceRelease

    static func genericPress(_ variation: Int) -> Self {
        Self(rawValue: (0..<5).contains(variation) ? variation : 0) ?? .generic0
    }

    var isRelease: Bool { rawValue >= Self.genericRelease.rawValue }

    var filename: String {
        switch self {
        case .generic0, .generic1, .generic2, .generic3, .generic4: "GENERIC_R\(rawValue).wav"
        case .genericRelease: "GENERIC.wav"
        case .spacePress, .spaceRelease: "SPACE.wav"
        case .enterPress, .enterRelease: "ENTER.wav"
        case .backspacePress, .backspaceRelease: "BACKSPACE.wav"
        }
    }
}

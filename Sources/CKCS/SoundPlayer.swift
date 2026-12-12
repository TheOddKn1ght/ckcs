import AVFoundation
import CoreAudio

struct SoundBank {
    let format: AVAudioFormat
    private let buffers: [Preset: [AVAudioPCMBuffer]]

    init(resources: URL) throws {
        guard let format = AVAudioFormat(standardFormatWithSampleRate: 48_000, channels: 1) else {
            throw BankError.invalidFormat
        }
        self.format = format
        var buffers: [Preset: [AVAudioPCMBuffer]] = [:]
        for preset in Preset.allCases where !preset.isVariation {
            let folder = resources.appendingPathComponent(preset.rawValue, isDirectory: true)
            buffers[preset] = try Sample.allCases.map { sample in
                let phase = sample.isRelease ? "release" : "press"
                let url = folder.appendingPathComponent(phase, isDirectory: true)
                    .appendingPathComponent(sample.filename)
                return try Self.readRecording(at: url, format: format)
            }
        }
        for preset in Preset.allCases {
            guard let variation = preset.variation else { continue }
            guard let source = buffers[variation.source] else { throw BankError.invalidFormat }
            buffers[preset] = try source.map { try Self.derive(from: $0, variation: variation, format: format) }
        }
        self.buffers = buffers
    }

    func buffer(preset: Preset, sample: Sample) -> AVAudioPCMBuffer? {
        buffers[preset]?[sample.rawValue]
    }

    private static func readRecording(at url: URL, format: AVAudioFormat) throws -> AVAudioPCMBuffer {
        let file = try AVAudioFile(forReading: url, commonFormat: .pcmFormatFloat32, interleaved: false)
        guard file.processingFormat.sampleRate == format.sampleRate,
              file.processingFormat.channelCount == format.channelCount,
              file.fileFormat.streamDescription.pointee.mBitsPerChannel == 16,
              let frames = AVAudioFrameCount(exactly: file.length), frames > 0,
              let buffer = AVAudioPCMBuffer(pcmFormat: format, frameCapacity: frames) else {
            throw BankError.invalidFormat
        }
        try file.read(into: buffer)
        guard buffer.frameLength == frames else { throw BankError.invalidFormat }
        return buffer
    }

    private static func derive(
        from source: AVAudioPCMBuffer, variation: SoundVariation, format: AVAudioFormat
    ) throws -> AVAudioPCMBuffer {
        let sourceLength = Int(source.frameLength)
        let length = Int(Double(sourceLength) / variation.pitch)
        guard let original = source.floatChannelData?[0],
              let buffer = AVAudioPCMBuffer(pcmFormat: format, frameCapacity: AVAudioFrameCount(length)),
              let destination = buffer.floatChannelData?[0] else { throw BankError.invalidFormat }
        buffer.frameLength = AVAudioFrameCount(length)

        for index in 0..<length {
            let position = Double(index) * variation.pitch
            let lower = Int(position)
            let first = original[lower]
            let second = lower + 1 < sourceLength ? original[lower + 1] : 0
            destination[index] = first + (second - first) * Float(position - Double(lower))
        }
        if variation.lowPass > 0 {
            filter(destination, length: length, cutoff: variation.lowPass, sampleRate: format.sampleRate)
            filter(destination, length: length, cutoff: variation.lowPass, sampleRate: format.sampleRate)
        }
        if variation.highPass > 0 {
            filter(destination, length: length, cutoff: variation.highPass, sampleRate: format.sampleRate,
                   highPass: true)
        }

        let originalPeak = UnsafeBufferPointer(start: original, count: sourceLength).reduce(0) { max($0, abs($1)) }
        let derivedPeak = UnsafeBufferPointer(start: destination, count: length).reduce(0) { max($0, abs($1)) }
        if derivedPeak > 0 {
            let scale = originalPeak / derivedPeak * variation.gain
            for index in 0..<length { destination[index] *= scale }
        }
        return buffer
    }

    private static func filter(
        _ samples: UnsafeMutablePointer<Float>, length: Int, cutoff: Float, sampleRate: Double,
        highPass: Bool = false
    ) {
        let amount = 1 - exp(-2 * Float.pi * cutoff / Float(sampleRate))
        var low: Float = 0
        for index in 0..<length {
            let value = samples[index]
            low += amount * (value - low)
            samples[index] = highPass ? value - low : low
        }
    }

    private enum BankError: Error {
        case invalidFormat
    }
}

@MainActor
final class SoundPlayer {
    private static let typingVoices = 0..<64
    private static let previewVoices = 64..<72
    private static let demonstration: [(press: Sample, release: Sample)] = [
        (.generic0, .genericRelease), (.generic1, .genericRelease), (.spacePress, .spaceRelease),
        (.generic3, .genericRelease), (.backspacePress, .backspaceRelease), (.enterPress, .enterRelease),
    ]

    private struct Voice {
        let node = AVAudioPlayerNode()
        var ticket: UInt64?
    }

    private let bank: SoundBank?
    private let engine = AVAudioEngine()
    private var voices: [Voice] = []
    private var nextTicket: UInt64 = 0
    private var nextStartAttempt = Date.distantPast
    private var configurationObserver: AudioConfigurationObserver?
    private var previewTask: Task<Void, Never>?

    private(set) var statusMessage: String?
    var volume = 40 {
        didSet { applyVolume() }
    }

    init(resources: URL) {
        do {
            bank = try SoundBank(resources: resources)
        } catch {
            bank = nil
            statusMessage = "Could not load bundled keyboard sounds."
            return
        }
        configurationObserver = AudioConfigurationObserver(engine: engine) { [weak self] in
            Task { @MainActor [weak self] in self?.configurationChanged() }
        }
        _ = startOutput()
    }

    func play(preset: Preset, sample: Sample) {
        guard engine.isRunning else {
            if bank != nil && volume > 0 && Date.now >= nextStartAttempt {
                DispatchQueue.main.async { [weak self] in self?.refresh() }
            }
            return
        }
        _ = schedule(preset: preset, sample: sample, in: Self.typingVoices)
    }

    func preview(preset: Preset) {
        stopPreview()
        previewTask = Task { @MainActor [weak self] in
            for key in Self.demonstration {
                guard !Task.isCancelled,
                      self?.schedule(preset: preset, sample: key.press, in: Self.previewVoices) == true else { return }
                try? await Task.sleep(nanoseconds: 55_000_000)
                guard !Task.isCancelled,
                      self?.schedule(preset: preset, sample: key.release, in: Self.previewVoices) == true else { return }
                try? await Task.sleep(nanoseconds: 80_000_000)
            }
        }
    }

    func stopTyping() {
        stopVoices(in: Self.typingVoices)
    }

    func stopPreview() {
        previewTask?.cancel()
        previewTask = nil
        stopVoices(in: Self.previewVoices)
    }

    func refresh() {
        _ = startOutput()
    }

    private func schedule(preset: Preset, sample: Sample, in pool: Range<Int>) -> Bool {
        guard volume > 0 else { return true }
        guard let buffer = bank?.buffer(preset: preset, sample: sample), startOutput() else { return false }
        let slot = pool.first(where: { voices[$0].ticket == nil })
            ?? pool.min(by: { (voices[$0].ticket ?? 0) < (voices[$1].ticket ?? 0) })
        guard let slot else { return false }
        stopVoice(slot)
        nextTicket &+= 1
        let ticket = nextTicket
        voices[slot].ticket = ticket

        let node = voices[slot].node
        node.volume = sample.isRelease ? 0.55 : 1
        node.scheduleBuffer(buffer, completionCallbackType: .dataRendered) { [weak self] _ in
            Task { @MainActor [weak self] in
                guard let self, self.voices[slot].ticket == ticket else { return }
                self.stopVoice(slot)
            }
        }
        node.play()
        return true
    }

    private func stopVoices(in pool: Range<Int>) {
        guard !voices.isEmpty else { return }
        for slot in pool { stopVoice(slot) }
    }

    private func stopVoice(_ slot: Int) {
        guard voices[slot].ticket != nil else { return }
        voices[slot].ticket = nil
        voices[slot].node.stop()
    }

    private func startOutput() -> Bool {
        guard let bank else { return false }
        if engine.isRunning { return true }
        guard Date.now >= nextStartAttempt else { return false }
        guard Self.hasDefaultOutputDevice() else {
            statusMessage = "No audio output is available."
            nextStartAttempt = Date.now.addingTimeInterval(2)
            return false
        }
        let outputFormat = engine.outputNode.outputFormat(forBus: 0)
        guard outputFormat.channelCount > 0, outputFormat.sampleRate > 0 else {
            statusMessage = "No audio output is available."
            nextStartAttempt = Date.now.addingTimeInterval(2)
            return false
        }
        if voices.isEmpty {
            voices = (0..<Self.previewVoices.upperBound).map { _ in Voice() }
            let mixer = engine.mainMixerNode
            for voice in voices {
                engine.attach(voice.node)
                engine.connect(voice.node, to: mixer, format: bank.format)
            }
            applyVolume()
        }
        do {
            try engine.start()
            statusMessage = nil
            return true
        } catch {
            statusMessage = "Could not start audio output. CKCS will retry."
            nextStartAttempt = Date.now.addingTimeInterval(2)
            return false
        }
    }

    private static func hasDefaultOutputDevice() -> Bool {
        var address = AudioObjectPropertyAddress(
            mSelector: kAudioHardwarePropertyDefaultOutputDevice,
            mScope: kAudioObjectPropertyScopeGlobal,
            mElement: kAudioObjectPropertyElementMain
        )
        var device = AudioDeviceID(kAudioObjectUnknown)
        var size = UInt32(MemoryLayout<AudioDeviceID>.size)
        let status = AudioObjectGetPropertyData(AudioObjectID(kAudioObjectSystemObject), &address, 0, nil, &size, &device)
        return status == noErr && device != kAudioObjectUnknown
    }

    private func applyVolume() {
        guard !voices.isEmpty else { return }
        engine.mainMixerNode.outputVolume = Float(min(max(volume, 0), 100)) / 100
    }

    private func configurationChanged() {
        stopTyping()
        stopPreview()
        nextStartAttempt = .distantPast
        _ = startOutput()
    }
}

private final class AudioConfigurationObserver {
    let token: NSObjectProtocol

    init(engine: AVAudioEngine, onChange: @escaping @Sendable () -> Void) {
        token = NotificationCenter.default.addObserver(
            forName: .AVAudioEngineConfigurationChange, object: engine, queue: nil
        ) { _ in onChange() }
    }

    deinit {
        NotificationCenter.default.removeObserver(token)
    }
}

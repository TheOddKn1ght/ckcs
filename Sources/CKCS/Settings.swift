import Foundation

struct Settings: Codable, Equatable {
    var enabled = true
    var preset = Preset.clicky
    var volume = 40
    var launchAtLogin = false

    init() {}

    init(from decoder: Decoder) throws {
        let values = try decoder.container(keyedBy: CodingKeys.self)
        enabled = try values.decodeIfPresent(Bool.self, forKey: .enabled) ?? enabled
        preset = try values.decodeIfPresent(Preset.self, forKey: .preset) ?? preset
        volume = try values.decodeIfPresent(Int.self, forKey: .volume) ?? volume
        launchAtLogin = try values.decodeIfPresent(Bool.self, forKey: .launchAtLogin) ?? launchAtLogin
        guard (0...100).contains(volume) else {
            throw DecodingError.dataCorruptedError(
                forKey: .volume, in: values, debugDescription: "Volume must be between 0 and 100."
            )
        }
    }
}

struct SettingsStore {
    let file: URL

    static let standard = SettingsStore(file: URL.applicationSupportDirectory
        .appendingPathComponent("app.ckcs.desktop", isDirectory: true)
        .appendingPathComponent("settings.json"))

    func load() throws -> Settings {
        do {
            return try JSONDecoder().decode(Settings.self, from: Data(contentsOf: file))
        } catch CocoaError.fileReadNoSuchFile {
            return Settings()
        }
    }

    func save(_ settings: Settings) throws {
        try FileManager.default.createDirectory(at: file.deletingLastPathComponent(), withIntermediateDirectories: true)
        let encoder = JSONEncoder()
        encoder.outputFormatting = [.prettyPrinted, .sortedKeys]
        try encoder.encode(settings).write(to: file, options: .atomic)
    }
}

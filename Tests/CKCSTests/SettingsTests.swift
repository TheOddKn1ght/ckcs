import Foundation
import Testing
@testable import CKCS

@Test func readsLegacyPreferences() throws {
    let json = Data(#"{"enabled":false,"preset":"mxblue","volume":50,"launchAtLogin":true,"theme":"dark"}"#.utf8)
    let settings = try JSONDecoder().decode(Settings.self, from: json)

    #expect(!settings.enabled)
    #expect(settings.preset == .mxBlue)
    #expect(settings.volume == 50)
    #expect(settings.launchAtLogin)
    #expect(try JSONDecoder().decode(Settings.self, from: Data("{}".utf8)) == Settings())
}

@Test func savesAtomicallyAndPreservesUnreadablePreferences() throws {
    let directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
    defer { try? FileManager.default.removeItem(at: directory) }
    let store = SettingsStore(file: directory.appendingPathComponent("settings.json"))

    #expect(try store.load() == Settings())

    var settings = Settings()
    settings.preset = .thock
    settings.volume = 51
    try store.save(settings)
    #expect(try store.load() == settings)

    let invalid = Data(#"{"volume":101}"#.utf8)
    try invalid.write(to: store.file)
    #expect(throws: DecodingError.self) { try store.load() }
    #expect(try Data(contentsOf: store.file) == invalid)
}

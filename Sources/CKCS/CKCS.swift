import AppKit
import CoreGraphics
import Darwin
import ServiceManagement

@main
struct CKCS {
    @MainActor static func main() {
        let resources = Bundle.main.resourceURL!.appendingPathComponent("sounds", isDirectory: true)
        if CommandLine.arguments.dropFirst().first == "--check-resources" {
            do {
                _ = try SoundBank(resources: resources)
                print("Verified \(Preset.allCases.count) presets and \(Sample.allCases.count) samples per preset.")
            } catch {
                FileHandle.standardError.write(Data("CKCS: \(error)\n".utf8))
                exit(EXIT_FAILURE)
            }
            return
        }

        let lockPath = FileManager.default.temporaryDirectory.appendingPathComponent("app.ckcs.desktop.lock").path
        let lock = open(lockPath, O_CREAT | O_RDWR | O_CLOEXEC | O_NOFOLLOW, S_IRUSR | S_IWUSR)
        guard lock >= 0 else {
            FileHandle.standardError.write(Data("CKCS could not create its instance lock.\n".utf8))
            exit(EXIT_FAILURE)
        }
        defer { close(lock) }
        guard flock(lock, LOCK_EX | LOCK_NB) == 0 else { return }

        let application = NSApplication.shared
        let delegate = MenuController(resources: resources)
        application.delegate = delegate
        application.setActivationPolicy(.accessory)
        withExtendedLifetime(delegate) { application.run() }
    }
}

@MainActor
private final class MenuController: NSObject, NSApplicationDelegate, NSMenuDelegate {
    private let store = SettingsStore.standard
    private var settings = Settings()
    private var preferencesMessage: String?
    private var loginMessage: String?
    private let sound: SoundPlayer
    private var statusItem: NSStatusItem?
    private let presetPopover = NSPopover()
    private lazy var keyboard = KeyboardMonitor(
        onSound: { [weak self] sample in
            guard let self else { return }
            self.sound.play(preset: self.settings.preset, sample: sample)
        },
        onReset: { [weak self] in self?.sound.stopTyping() }
    )

    init(resources: URL) {
        sound = SoundPlayer(resources: resources)
    }

    func applicationDidFinishLaunching(_ notification: Notification) {
        do {
            settings = try store.load()
        } catch {
            preferencesMessage = "Preferences could not be read. Defaults are active."
        }
        sound.volume = settings.volume

        let item = NSStatusBar.system.statusItem(withLength: NSStatusItem.squareLength)
        let menu = NSMenu(title: "CKCS")
        menu.delegate = self
        menu.autoenablesItems = false
        item.menu = menu
        statusItem = item
        updateIcon()
        keyboard.setEnabled(settings.enabled)
    }

    func applicationWillTerminate(_ notification: Notification) {
        keyboard.setEnabled(false)
        sound.stopPreview()
    }

    func menuWillOpen(_ menu: NSMenu) {
        if presetPopover.isShown { presetPopover.close() }
    }

    func menuNeedsUpdate(_ menu: NSMenu) {
        keyboard.refresh()
        sound.refresh()
        menu.removeAllItems()
        let enabled = action("Keyboard Sounds", #selector(toggleSounds))
        enabled.state = settings.enabled ? .on : .off
        menu.addItem(enabled)

        switch keyboard.status {
        case .inactive, .ready:
            break
        case .needsPermission:
            menu.addItem(action("Allow Input Monitoring…", #selector(requestKeyboardAccess)))
        case .unavailable:
            menu.addItem(action("Retry Keyboard Access", #selector(retryKeyboardAccess)))
        case .protectedInput:
            menu.addItem(message("Paused for Secure Input"))
        }

        if let messageText = sound.statusMessage {
            menu.addItem(message(messageText))
        }

        menu.addItem(.separator())
        menu.addItem(action("Preset: \(settings.preset.title)…", #selector(showPresetPicker)))
        menu.addItem(action("Preview \(settings.preset.title)", #selector(previewCurrent)))
        menu.addItem(previewMenu())
        menu.addItem(volumeItem())

        menu.addItem(.separator())
        let loginStatus = SMAppService.mainApp.status
        let loginItem = action("Launch at Login", #selector(toggleLogin))
        if loginStatus == .enabled { loginItem.state = .on }
        if loginStatus == .requiresApproval {
            loginItem.state = .mixed
        }
        menu.addItem(loginItem)
        if loginStatus == .requiresApproval {
            menu.addItem(action("Approve Login Item in System Settings…", #selector(openLoginSettings)))
        }
        if let loginMessage { menu.addItem(message(loginMessage)) }
        if let preferencesMessage { menu.addItem(message(preferencesMessage)) }

        menu.addItem(.separator())
        let quit = action("Quit CKCS", #selector(quit))
        quit.keyEquivalent = "q"
        menu.addItem(quit)
    }

    private func action(_ title: String, _ selector: Selector) -> NSMenuItem {
        let item = NSMenuItem(title: title, action: selector, keyEquivalent: "")
        item.target = self
        return item
    }

    private func message(_ title: String) -> NSMenuItem {
        let item = NSMenuItem(title: title, action: nil, keyEquivalent: "")
        item.isEnabled = false
        return item
    }

    private func previewMenu() -> NSMenuItem {
        let title = "Preview Another Preset"
        let root = NSMenuItem(title: title, action: nil, keyEquivalent: "")
        let menu = NSMenu(title: title)
        let groups = [("Recorded Switches", false), ("Tuned Variations", true)]
        for (groupTitle, isVariation) in groups {
            let category = NSMenuItem(title: groupTitle, action: nil, keyEquivalent: "")
            let submenu = NSMenu(title: groupTitle)
            for preset in Preset.allCases where preset.isVariation == isVariation {
                let item = action(preset.title, #selector(previewPreset))
                item.representedObject = preset.rawValue
                submenu.addItem(item)
            }
            category.submenu = submenu
            menu.addItem(category)
        }
        root.submenu = menu
        return root
    }

    private func volumeItem() -> NSMenuItem {
        let item = NSMenuItem(title: "Volume", action: nil, keyEquivalent: "")
        let view = NSView(frame: NSRect(x: 0, y: 0, width: 230, height: 45))
        let label = NSTextField(labelWithString: "Volume")
        label.frame = NSRect(x: 18, y: 23, width: 190, height: 17)
        let slider = NSSlider(value: Double(settings.volume), minValue: 0, maxValue: 100,
                              target: self, action: #selector(changeVolume(_:)))
        slider.setAccessibilityLabel("Volume")
        slider.frame = NSRect(x: 16, y: 4, width: 198, height: 20)
        slider.controlSize = .small
        slider.isContinuous = false
        view.addSubview(label)
        view.addSubview(slider)
        item.view = view
        return item
    }

    private func updateIcon() {
        let label = settings.enabled ? "CKCS: Keyboard Sounds On" : "CKCS: Keyboard Sounds Off"
        let button = statusItem?.button
        let symbol = settings.enabled ? "keyboard.fill" : "keyboard"
        let image = NSImage(systemSymbolName: symbol, accessibilityDescription: label)
            ?? NSImage(systemSymbolName: "keyboard", accessibilityDescription: label)
        button?.image = image
        if image == nil {
            statusItem?.length = NSStatusItem.variableLength
            button?.title = "CKCS"
        }
        button?.setAccessibilityLabel(label)
        button?.toolTip = label
    }

    @discardableResult
    private func save(_ next: Settings) -> Bool {
        guard settings != next else { return true }
        do {
            try store.save(next)
            settings = next
            preferencesMessage = nil
            return true
        } catch {
            preferencesMessage = "Could not save preferences."
            return false
        }
    }

    @objc private func toggleSounds() {
        var next = settings
        next.enabled.toggle()
        guard save(next) else { return }
        keyboard.setEnabled(next.enabled)
        updateIcon()
    }

    @objc private func showPresetPicker() {
        guard let button = statusItem?.button else { return }
        presetPopover.behavior = .transient
        presetPopover.contentViewController = PresetPicker(preset: settings.preset) { [weak self] preset in
            self?.selectPreset(preset) ?? preset
        }
        presetPopover.show(relativeTo: button.bounds, of: button, preferredEdge: .minY)
    }

    private func selectPreset(_ preset: Preset) -> Preset {
        guard preset != settings.preset else { return preset }
        var next = settings
        next.preset = preset
        if save(next) {
            keyboard.reset()
            sound.preview(preset: preset)
        }
        return settings.preset
    }

    @objc private func changeVolume(_ slider: NSSlider) {
        var next = settings
        next.volume = slider.integerValue
        if save(next) {
            sound.volume = next.volume
        } else {
            slider.integerValue = settings.volume
        }
    }

    @objc private func previewCurrent() {
        sound.preview(preset: settings.preset)
    }

    @objc private func previewPreset(_ item: NSMenuItem) {
        guard let id = item.representedObject as? String, let preset = Preset(rawValue: id) else { return }
        sound.preview(preset: preset)
    }

    @objc private func requestKeyboardAccess() {
        if !CGRequestListenEventAccess() {
            let url = URL(string: "x-apple.systempreferences:com.apple.preference.security?Privacy_ListenEvent")!
            NSWorkspace.shared.open(url)
        }
        keyboard.refresh()
    }

    @objc private func retryKeyboardAccess() {
        keyboard.refresh()
    }

    @objc private func toggleLogin() {
        let item = SMAppService.mainApp
        let enable = item.status != .enabled && item.status != .requiresApproval
        do {
            if enable { try item.register() } else { try item.unregister() }
            loginMessage = nil
            var next = settings
            next.launchAtLogin = enable
            save(next)
            if item.status == .requiresApproval { openLoginSettings() }
        } catch {
            loginMessage = "Could not change the login item."
        }
    }

    @objc private func openLoginSettings() {
        SMAppService.openSystemSettingsLoginItems()
    }

    @objc private func quit() {
        NSApplication.shared.terminate(nil)
    }
}

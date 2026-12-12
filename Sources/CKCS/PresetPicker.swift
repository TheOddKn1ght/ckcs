import AppKit

@MainActor
final class PresetPicker: NSViewController, NSTableViewDataSource, NSTableViewDelegate {
    private let select: (Preset) -> Preset
    private var activePreset: Preset
    private var presets: [Preset] = []
    private var updatingSelection = false
    private let table = NSTableView()
    private lazy var groupPicker = NSSegmentedControl(
        labels: ["Recorded Switches", "Tuned Variations"],
        trackingMode: .selectOne, target: self, action: #selector(changeGroup)
    )

    init(preset: Preset, select: @escaping (Preset) -> Preset) {
        activePreset = preset
        self.select = select
        super.init(nibName: nil, bundle: nil)
    }

    required init?(coder: NSCoder) { nil }

    override func loadView() {
        let root = NSView(frame: NSRect(x: 0, y: 0, width: 290, height: 330))
        view = root

        groupPicker.setAccessibilityLabel("Preset Category")
        groupPicker.selectedSegment = activePreset.isVariation ? 1 : 0
        groupPicker.translatesAutoresizingMaskIntoConstraints = false
        root.addSubview(groupPicker)

        let column = NSTableColumn(identifier: NSUserInterfaceItemIdentifier("Preset"))
        table.addTableColumn(column)
        table.headerView = nil
        table.style = .inset
        table.rowHeight = 24
        table.allowsEmptySelection = true
        table.autoresizingMask = .width
        table.delegate = self
        table.dataSource = self
        table.setAccessibilityLabel("Presets")

        let scroll = NSScrollView()
        scroll.documentView = table
        scroll.hasVerticalScroller = true
        scroll.translatesAutoresizingMaskIntoConstraints = false
        root.addSubview(scroll)

        NSLayoutConstraint.activate([
            groupPicker.centerXAnchor.constraint(equalTo: root.centerXAnchor),
            groupPicker.topAnchor.constraint(equalTo: root.topAnchor, constant: 12),
            scroll.topAnchor.constraint(equalTo: groupPicker.bottomAnchor, constant: 8),
            scroll.leadingAnchor.constraint(equalTo: root.leadingAnchor, constant: 6),
            scroll.trailingAnchor.constraint(equalTo: root.trailingAnchor, constant: -6),
            scroll.bottomAnchor.constraint(equalTo: root.bottomAnchor, constant: -6)
        ])
        changeGroup()
    }

    override func viewDidAppear() {
        super.viewDidAppear()
        view.window?.makeFirstResponder(table)
        table.scrollRowToVisible(table.selectedRow >= 0 ? table.selectedRow : 0)
    }

    @objc private func changeGroup() {
        presets = Preset.allCases.filter { $0.isVariation == (groupPicker.selectedSegment == 1) }
        updatingSelection = true
        table.reloadData()
        restoreSelection()
        table.scrollRowToVisible(table.selectedRow >= 0 ? table.selectedRow : 0)
        updatingSelection = false
    }

    private func restoreSelection() {
        let selection = presets.firstIndex(of: activePreset).map(IndexSet.init(integer:)) ?? IndexSet()
        table.selectRowIndexes(selection, byExtendingSelection: false)
    }

    func numberOfRows(in tableView: NSTableView) -> Int { presets.count }

    func tableView(_ tableView: NSTableView, viewFor tableColumn: NSTableColumn?, row: Int) -> NSView? {
        let cell = NSTableCellView()
        let label = NSTextField(labelWithString: presets[row].title)
        label.translatesAutoresizingMaskIntoConstraints = false
        cell.addSubview(label)
        cell.textField = label
        NSLayoutConstraint.activate([
            label.centerYAnchor.constraint(equalTo: cell.centerYAnchor),
            label.leadingAnchor.constraint(equalTo: cell.leadingAnchor, constant: 6),
            label.trailingAnchor.constraint(lessThanOrEqualTo: cell.trailingAnchor, constant: -6)
        ])
        return cell
    }

    func tableViewSelectionDidChange(_ notification: Notification) {
        guard !updatingSelection, presets.indices.contains(table.selectedRow) else { return }
        let preset = presets[table.selectedRow]
        guard preset != activePreset else { return }
        activePreset = select(preset)
        if activePreset != preset {
            updatingSelection = true
            restoreSelection()
            updatingSelection = false
        }
    }
}

# Building CKCS

Install the Apple Command Line Tools for Xcode 16 or newer, or use a
corresponding installation of Xcode. Run these commands from the repository
directory to test, build, and check the bundled sounds.

```sh
swift test --disable-xctest
./scripts/build-app.sh
dist/CKCS.app/Contents/MacOS/ckcs --check-resources
```

The script builds one app for Apple silicon and Intel, validates its signature,
and writes it to `dist/CKCS.app`. Pass an output directory as the first argument
to place the app elsewhere. The default signature is ad hoc, for local use.
macOS may ask for Input Monitoring again after replacing the app or rebuilding.

To sign with an installed Developer ID Application certificate, set
`CKCS_SIGNING_IDENTITY` to its signing identity before running the build script.
The signed bundle can then be submitted to Apple for notarization.
[Apple's notarization guide](https://developer.apple.com/documentation/security/notarizing-macos-software-before-distribution)

For regular use, copy the app to Applications and open that copy. CKCS reads
existing preferences from
`~/Library/Application Support/app.ckcs.desktop/settings.json`.

The Launch at Login menu uses macOS login items. If an earlier CKCS installation
created `~/Library/LaunchAgents/CKCS.plist`, disable that legacy launcher before
enabling the new login item.

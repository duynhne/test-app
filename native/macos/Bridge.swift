import AppKit
import AVFoundation
import CoreMedia
import ScreenCaptureKit
import Translation

private struct Target: Encodable {
    let pid: Int32
    let bundle: String
    let name: String
}

private final class Sink: NSObject, SCStreamOutput, SCStreamDelegate {
    let audio = DispatchQueue(label: "loi.capture")
    private let writer = DispatchQueue(label: "loi.audio.pipe")
    private let slots = DispatchSemaphore(value: 32)
    private let downmix = Downmix()
    // Access only from the serial audio queue.
    private var sentPCM = false

    func watchFirstFrame() {
        audio.asyncAfter(deadline: .now() + 20) { [weak self] in
            if let self, !self.sentPCM { exit(13) }
        }
    }

    func stream(_ stream: SCStream, didStopWithError error: Error) { exit(captureExit(error, fallback: 4)) }

    func stream(_ stream: SCStream, didOutputSampleBuffer sample: CMSampleBuffer, of type: SCStreamOutputType) {
        guard type == .audio, sample.isValid, sample.numSamples > 0 else { return }
        guard let desc = sample.formatDescription,
              let pcm = AVAudioPCMBuffer(pcmFormat: AVAudioFormat(cmAudioFormatDescription: desc),
                                         frameCapacity: AVAudioFrameCount(sample.numSamples))
        else { exit(5) }
        pcm.frameLength = pcm.frameCapacity
        do {
            try sample.copyPCMData(fromRange: 0..<sample.numSamples, into: pcm.mutableAudioBufferList)
            let data = try downmix.convert(pcm)
            if !data.isEmpty { sentPCM = true }
            // Never wait for inference inside the capture callback. Fail closed on overflow.
            guard slots.wait(timeout: .now()) == .success else { exit(6) }
            writer.async { [slots] in
                defer { slots.signal() }
                do { try FileHandle.standardOutput.write(contentsOf: data) }
                catch { exit(7) }
            }
        } catch { exit(5) }
    }
}

// One accessory process per session. The picker returns the authorization
// with the filter. Never enumerate all screen content or rebuild that filter.
private final class ShareSession: NSObject, SCContentSharingPickerObserver {
    private let parent: Int32
    private var gate: SelectionGate
    private var active: SCStream?
    private let sink = Sink()

    init(pid: Int32, bundle: String, parent: Int32) {
        self.parent = parent
        self.gate = SelectionGate(pid: pid, bundle: bundle)
        super.init()
    }

    @MainActor
    private func sourceIsCurrent() -> Bool {
        guard getppid() == parent,
              let app = NSRunningApplication(processIdentifier: gate.pid),
              !app.isTerminated, app.bundleIdentifier == gate.bundle else { return false }
        return true
    }

    @MainActor
    private func watchSource() {
        guard sourceIsCurrent() else { exit(9) }
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.5) { [weak self] in
            self?.watchSource()
        }
    }

    @MainActor
    func run() {
        let app = NSApplication.shared
        app.setActivationPolicy(.accessory)
        let picker = SCContentSharingPicker.shared
        picker.defaultConfiguration = pickerConfiguration()
        picker.add(self)
        picker.isActive = true
        DispatchQueue.main.async { [self] in
            watchSource()
            app.activate()
            picker.present()
        }
        // Keep the observer alive throughout selection and streaming.
        withExtendedLifetime(self) { app.run() }
        picker.remove(self)
        picker.isActive = false
        exit(4)
    }

    func contentSharingPicker(_ picker: SCContentSharingPicker, didCancelFor stream: SCStream?) {
        DispatchQueue.main.async { [self] in
            guard !gate.closed else { return }
            gate.cancel()
            exit(10)
        }
    }

    func contentSharingPickerStartDidFailWithError(_ error: Error) {
        DispatchQueue.main.async { [self] in
            guard !gate.closed else { return }
            gate.cancel()
            exit(captureExit(error, fallback: 12))
        }
    }

    func contentSharingPicker(_ picker: SCContentSharingPicker,
                              didUpdateWith filter: SCContentFilter, for stream: SCStream?) {
        DispatchQueue.main.async { [self] in
            guard !gate.closed else { return }
            guard sourceIsCurrent() else { exit(9) }
            let sources = filter.includedApplications.map { ($0.processID, $0.bundleIdentifier) }
            guard stream == nil, gate.accept(sources) else { exit(11) }
            start(filter)
        }
    }

    @MainActor
    private func start(_ filter: SCContentFilter) {
        let config = SCStreamConfiguration()
        config.capturesAudio = true
        config.captureMicrophone = false
        config.excludesCurrentProcessAudio = true
        config.sampleRate = 48_000
        config.channelCount = 2
        config.width = 64
        config.height = 64
        config.minimumFrameInterval = CMTime(value: 1, timescale: 1)
        let stream = SCStream(filter: filter, configuration: config, delegate: sink)
        active = stream
        do {
            try stream.addStreamOutput(sink, type: .audio, sampleHandlerQueue: sink.audio)
            // Screen samples are discarded at the first guard in Sink.
            try stream.addStreamOutput(sink, type: .screen, sampleHandlerQueue: .main)
            stream.startCapture { [sink] error in
                if let error { exit(captureExit(error)) }
                sink.watchFirstFrame()
            }
        } catch { exit(captureExit(error)) }
    }
}

@main
struct Bridge {
    @MainActor
    static func main() {
        let args = CommandLine.arguments
        let parent = getppid()
        guard args.count > 1 else { exit(2) }
        switch args[1] {
        case "picker-protocol":
            print("single-app-v1")
        case "list":
            let apps = NSWorkspace.shared.runningApplications.compactMap { app -> Target? in
                guard app.activationPolicy == .regular, app.processIdentifier != parent,
                      let name = app.localizedName, let bundle = app.bundleIdentifier else { return nil }
                return Target(pid: app.processIdentifier, bundle: bundle, name: name)
            }
            do { FileHandle.standardOutput.write(try JSONEncoder().encode(apps)) }
            catch { exit(3) }
        case "translate":
            Task { @MainActor in
                do { try await translate(); exit(0) }
                catch { exit(3) }
            }
            dispatchMain()
        case "pick-audio":
            guard args.count == 4, let pid = Int32(args[2]), pid > 0,
                  pid != parent, !args[3].isEmpty else { exit(2) }
            ShareSession(pid: pid, bundle: args[3], parent: parent).run()
        default: exit(2)
        }
    }

    @MainActor
    private static func translate() async throws {
        let translator = TranslationSession(installedSource: Locale.Language(identifier: "en"),
                                            target: Locale.Language(identifier: "vi"))
        while let line = readLine() {
            var reply: String?
            if let source = try? JSONDecoder().decode(String.self, from: Data(line.utf8)) {
                do { reply = try await translator.translate(source).targetText }
                catch { reply = nil }
            }
            var encoded = try JSONEncoder().encode(reply)
            encoded.append(10)
            try FileHandle.standardOutput.write(contentsOf: encoded)
        }
    }
}

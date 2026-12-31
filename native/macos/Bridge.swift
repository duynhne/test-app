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

@main
struct Bridge {
    @MainActor
    static func main() async {
        do {
            let args = CommandLine.arguments
            let parent = getppid()
            guard args.count > 1 else { exit(2) }
            switch args[1] {
            case "list":
                let apps = NSWorkspace.shared.runningApplications.compactMap { app -> Target? in
                    guard app.activationPolicy == .regular, app.processIdentifier != parent,
                          let name = app.localizedName, let bundle = app.bundleIdentifier else { return nil }
                    return Target(pid: app.processIdentifier, bundle: bundle, name: name)
                }
                FileHandle.standardOutput.write(try JSONEncoder().encode(apps))
            case "translate":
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
            case "audio":
                guard args.count == 4, let pid = Int32(args[2]), pid != parent else { exit(2) }
                let content = try await SCShareableContent.excludingDesktopWindows(false, onScreenWindowsOnly: false)
                guard let app = content.applications.first(where: {
                    allowed(pid: pid, bundle: args[3], actualPID: $0.processID, actualBundle: $0.bundleIdentifier)
                }), let display = content.displays.first else { throw CaptureError.missing }
                let filter = SCContentFilter(display: display, including: [app], exceptingWindows: [])
                let config = SCStreamConfiguration()
                config.capturesAudio = true
                config.captureMicrophone = false
                config.excludesCurrentProcessAudio = true
                config.sampleRate = 48_000
                config.channelCount = 2
                config.width = 64
                config.height = 64
                config.minimumFrameInterval = CMTime(value: 1, timescale: 1)
                let sink = Sink()
                let stream = SCStream(filter: filter, configuration: config, delegate: sink)
                try stream.addStreamOutput(sink, type: .audio, sampleHandlerQueue: sink.audio)
                try stream.addStreamOutput(sink, type: .screen, sampleHandlerQueue: .main)
                try await stream.startCapture()
                while getppid() == parent, let app = NSRunningApplication(processIdentifier: pid),
                      !app.isTerminated, app.bundleIdentifier == args[3] {
                    try await Task.sleep(for: .milliseconds(250))
                }
                try await stream.stopCapture()
                withExtendedLifetime(sink) {}
            default: exit(2)
            }
        } catch { exit(captureExit(error)) }
    }
}

import AVFoundation
import Foundation
import ScreenCaptureKit

func captureExit(_ error: Error, fallback: Int32 = 3) -> Int32 {
    if let failure = error as? CaptureError {
        switch failure {
        case .missing: return 9
        case .invalid: return 5
        }
    }
    let failure = error as NSError
    if failure.domain == SCStreamError.errorDomain,
       failure.code == SCStreamError.Code.userDeclined.rawValue { return 8 }
    return fallback
}

enum CaptureError: Error { case invalid, missing }

func allowed(pid: Int32, bundle: String, actualPID: Int32, actualBundle: String) -> Bool {
    pid > 0 && !bundle.isEmpty && pid == actualPID && bundle == actualBundle
}

// One instance per session. Called only from the serial SCStream audio queue.
final class Downmix {
    private let mono = AVAudioFormat(standardFormatWithSampleRate: 16_000, channels: 1)!
    private var converter: AVAudioConverter?

    func convert(_ input: AVAudioPCMBuffer) throws -> Data {
        guard input.format.sampleRate > 0 else { throw CaptureError.invalid }
        if converter?.inputFormat != input.format {
            converter = AVAudioConverter(from: input.format, to: mono)
        }
        let capacity = AVAudioFrameCount(ceil(Double(input.frameLength) * 16000 / input.format.sampleRate)) + 256
        guard let converter, let output = AVAudioPCMBuffer(pcmFormat: mono, frameCapacity: capacity)
        else { throw CaptureError.invalid }
        var supplied = false
        var error: NSError?
        let result = converter.convert(to: output, error: &error) { _, status in
            if supplied {
                status.pointee = .noDataNow
                return nil
            }
            supplied = true
            status.pointee = .haveData
            return input
        }
        guard result != .error, let pointer = output.floatChannelData?[0] else { throw CaptureError.invalid }
        return Data(bytes: pointer, count: Int(output.frameLength) * MemoryLayout<Float>.size)
    }
}

// Single-use gate. Only the main thread mutates it. No capture is started
// unless the application selected by the system matches the requested process.
struct SelectionGate {
    let pid: Int32
    let bundle: String
    private(set) var closed = false

    init(pid: Int32, bundle: String) {
        self.pid = pid
        self.bundle = bundle
    }

    mutating func accept(_ sources: [(Int32, String)]) -> Bool {
        guard !closed, sources.count == 1, let source = sources.first,
              allowed(pid: pid, bundle: bundle, actualPID: source.0, actualBundle: source.1)
        else { return false }
        closed = true
        return true
    }

    mutating func cancel() { closed = true }
}

func pickerConfiguration() -> SCContentSharingPickerConfiguration {
    var config = SCContentSharingPickerConfiguration()
    config.allowedPickerModes = [.singleApplication]
    config.allowsChangingSelectedContent = false
    return config
}

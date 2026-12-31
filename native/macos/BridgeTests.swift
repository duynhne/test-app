import AVFoundation
import Foundation
import ScreenCaptureKit

// No capture, permissions, network, language packs or real user data.
@main
struct BridgeTests {
    static func main() throws {
        let denied = NSError(domain: SCStreamError.errorDomain, code: SCStreamError.Code.userDeclined.rawValue)
        precondition(captureExit(denied) == 8)
        precondition(captureExit(CaptureError.missing) == 9)
        precondition(captureExit(CaptureError.invalid) == 5)
        precondition(captureExit(NSError(domain: "Other", code: denied.code)) == 3)
        let format = AVAudioFormat(standardFormatWithSampleRate: 48_000, channels: 2)!
        let pcm = AVAudioPCMBuffer(pcmFormat: format, frameCapacity: 4800)!
        pcm.frameLength = 4800
        for channel in 0..<2 {
            for frame in 0..<4800 { pcm.floatChannelData![channel][frame] = 0.25 }
        }
        let converter = Downmix()
        let bytes = try converter.convert(pcm)
        precondition(bytes.count > 5400 && bytes.count <= 6500)
        precondition(bytes.count.isMultiple(of: 4))
        let sample = bytes.withUnsafeBytes { $0.loadUnaligned(fromByteOffset: 2048, as: Float.self) }
        precondition(abs(sample - 0.25) < 0.02)
        precondition(allowed(pid: 9, bundle: "app", actualPID: 9, actualBundle: "app"))
        precondition(!allowed(pid: 9, bundle: "app", actualPID: 9, actualBundle: "other"))
        precondition(!allowed(pid: 9, bundle: "app", actualPID: 10, actualBundle: "app"))
    }
}

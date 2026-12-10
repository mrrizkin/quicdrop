import ExpoModulesCore
import UIKit
import qd_mobileFFI

/// Starts the Rust daemon and hands the loopback address and token to JavaScript.
///
/// iOS gives a leaving app a short grace period instead of a long-lived service, so the daemon
/// asks for a background task while the process still has one and ends it on `stop()`.
public class QuicdropModule: Module {
  private var backgroundTask: UIBackgroundTaskIdentifier = .invalid

  private func beginBackgroundTask() {
    DispatchQueue.main.async { [weak self] in
      guard let self, self.backgroundTask == .invalid else { return }
      self.backgroundTask = UIApplication.shared.beginBackgroundTask(withName: "QuicDrop transfer") {
        [weak self] in
        self?.endBackgroundTask()
      }
    }
  }

  private func endBackgroundTask() {
    DispatchQueue.main.async { [weak self] in
      guard let self, self.backgroundTask != .invalid else { return }
      UIApplication.shared.endBackgroundTask(self.backgroundTask)
      self.backgroundTask = .invalid
    }
  }

  public func definition() -> ModuleDefinition {
    Name("Quicdrop")

    AsyncFunction("start") { (configJson: String) throws -> String in
      let data = configJson.data(using: .utf8) ?? Data()
      let json = (try? JSONSerialization.jsonObject(with: data)) as? [String: Any] ?? [:]
      let config = MobileConfig(
        outDir: json["outDir"] as? String ?? "",
        name: json["name"] as? String ?? "",
        policy: json["policy"] as? String ?? "ask",
        configDir: json["configDir"] as? String
      )
      let daemon = try start(config: config)
      beginBackgroundTask()
      let result: [String: Any] = [
        "addr": daemon.addr,
        "token": daemon.token,
        "outDir": config.outDir,
      ]
      let payload = try JSONSerialization.data(withJSONObject: result)
      return String(data: payload, encoding: .utf8) ?? "{}"
    }

    AsyncFunction("stop") {
      stop()
      endBackgroundTask()
    }

    OnDestroy {
      stop()
      endBackgroundTask()
    }
  }
}

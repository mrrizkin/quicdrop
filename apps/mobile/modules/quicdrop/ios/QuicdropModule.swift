import ExpoModulesCore
import qd_mobileFFI

/// Starts the Rust daemon and hands the loopback address and token to JavaScript.
public class QuicdropModule: Module {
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
    }

    OnDestroy {
      stop()
    }
  }
}

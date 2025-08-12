import SwiftRs
import Tauri
import UIKit
import WebKit
import Intercom

class PingArgs: Decodable {
  let value: String?
}

class ExamplePlugin: Plugin {
  @objc public func ping(_ invoke: Invoke) throws {
    Intercom.enableLogging()
    let args = try invoke.parseArgs(PingArgs.self)
    invoke.resolve(["value": args.value ?? ""])
  }
}

@_cdecl("init_plugin_xcode_intercom")
func initPlugin() -> Plugin {
  return ExamplePlugin()
}

import Foundation

enum HelperClientError: Error, LocalizedError {
    case timeout(String)
    case xpc(String)

    var errorDescription: String? {
        switch self {
        case let .timeout(operation): return "timed out waiting for helper during \(operation)"
        case let .xpc(detail): return detail
        }
    }
}

final class PowerHelperClient {
    private let connection: NSXPCConnection

    init() {
        connection = NSXPCConnection(machServiceName: PhinPowerHelperConstants.machServiceName, options: .privileged)
        connection.remoteObjectInterface = NSXPCInterface(with: PhinPowerHelperProtocol.self)
        connection.resume()
    }

    func invalidate() {
        connection.invalidate()
    }

    func call(
        operation: String,
        timeout: TimeInterval = 5,
        invoke: (PhinPowerHelperProtocol, @escaping (NSDictionary) -> Void) -> Void
    ) -> NSDictionary {
        let semaphore = DispatchSemaphore(value: 0)
        var response: NSDictionary?
        var proxyError: Error?

        let proxy = connection.remoteObjectProxyWithErrorHandler { error in
            proxyError = error
            semaphore.signal()
        } as? PhinPowerHelperProtocol

        guard let proxy else {
            return errorResult(operation: operation, detail: "could not create helper proxy")
        }

        invoke(proxy) { result in
            response = result
            semaphore.signal()
        }

        if semaphore.wait(timeout: .now() + timeout) == .timedOut {
            return errorResult(operation: operation, detail: HelperClientError.timeout(operation).localizedDescription)
        }
        if let response {
            return response
        }
        return errorResult(
            operation: operation,
            detail: proxyError?.localizedDescription ?? "helper returned no response"
        )
    }

    private func errorResult(operation: String, detail: String) -> NSDictionary {
        [
            "ok": false,
            "operation": operation,
            "detail": detail,
            "at": ISO8601DateFormatter().string(from: Date())
        ]
    }
}

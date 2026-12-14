import Foundation

let connection = NSXPCConnection(machServiceName: PhinM0Constants.machServiceName, options: .privileged)
connection.remoteObjectInterface = NSXPCInterface(with: PhinM0HelperProtocol.self)
connection.resume()

let semaphore = DispatchSemaphore(value: 0)
var response: NSDictionary?
var xpcError: Error?
let proxy = connection.remoteObjectProxyWithErrorHandler { error in
    xpcError = error
    semaphore.signal()
} as? PhinM0HelperProtocol

if let proxy {
    proxy.ping { result in
        response = result
        semaphore.signal()
    }
} else {
    semaphore.signal()
}

_ = semaphore.wait(timeout: .now() + 5)
connection.invalidate()

if let response, response["ok"] as? Bool == true {
    print("SIGNATURE_CHECK_FAILED: differently signed client received a successful response")
    exit(1)
}

if let xpcError {
    print("rejected_as_expected: \(xpcError.localizedDescription)")
} else if let response {
    print("rejected_as_expected: \(response)")
} else {
    print("rejected_as_expected: no response before timeout")
}
exit(0)

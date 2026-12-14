use phin_core::PhinEngine;
use phin_ipc::DispatcherResponse;
use serde_json::Value;

fn dispatch(line: &str) -> DispatcherResponse {
    phin_ipc::dispatch_json_rpc_request(line, &PhinEngine::new())
}

fn single_json(response: DispatcherResponse) -> Value {
    let DispatcherResponse::Single { json } = response else {
        panic!("expected a single JSON-RPC response");
    };
    serde_json::from_str(&json).unwrap()
}

#[test]
fn status_get_returns_the_status_report_as_json_rpc_result() {
    let response = single_json(dispatch(
        r#"{"jsonrpc":"2.0","id":1,"method":"status.get","params":null}"#,
    ));

    assert_eq!(response["jsonrpc"], "2.0");
    assert_eq!(response["id"], 1);
    assert_eq!(response["result"]["awake"], false);
    assert_eq!(response["result"]["sessions"], serde_json::json!([]));
}

#[test]
fn an_unknown_method_returns_a_json_rpc_method_not_found_error() {
    let response = single_json(dispatch(
        r#"{"jsonrpc":"2.0","id":"abc","method":"session.start","params":null}"#,
    ));

    assert_eq!(response["id"], "abc");
    assert_eq!(response["error"]["code"], -32_601);
    assert!(response.get("result").is_none());
}

#[test]
fn malformed_json_returns_a_json_rpc_parse_error() {
    let response = single_json(dispatch("{not json"));

    assert_eq!(response["id"], Value::Null);
    assert_eq!(response["error"]["code"], -32_700);
}

#[test]
fn status_subscribe_returns_an_initial_subscription_response() {
    let response =
        dispatch(r#"{"jsonrpc":"2.0","id":7,"method":"status.subscribe","params":null}"#);

    let DispatcherResponse::SubscriptionStarted { initial_json } = response else {
        panic!("expected a subscription response");
    };
    let json: Value = serde_json::from_str(&initial_json).unwrap();
    assert_eq!(json["id"], 7);
    assert_eq!(json["result"]["awake"], false);
}

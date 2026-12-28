use std::{
    io::{Read, Write},
    net::TcpListener,
    time::Duration,
};

use serde_json::json;
use svix::{
    api::{MessageListOptions, Svix, SvixOptions},
    error::Error,
    models::{ApplicationIn, MessageIn},
};

use wiremock::{
    matchers::{method, path, query_param},
    Mock, MockServer, ResponseTemplate,
};

trait MockServerExt {
    fn svix_client(&self) -> Svix;
}

impl MockServerExt for MockServer {
    fn svix_client(&self) -> Svix {
        Svix::new(
            "token".to_owned(),
            Some(SvixOptions {
                server_url: Some(self.uri()),
                ..Default::default()
            }),
        )
    }
}

#[tokio::test]
async fn test_urlencoded_octothorpe() {
    let mock_server = MockServer::start().await;

    let json_body =
        r#"{"data":[],"done":true,"iterator":"iterator-str","prevIterator":"prevIterator-str"}"#;
    Mock::given(method("GET"))
        .and(path("/api/v1/app/app_id/msg"))
        .respond_with(ResponseTemplate::new(200).set_body_string(json_body))
        .mount(&mock_server)
        .await;

    mock_server
        .svix_client()
        .message()
        .list(
            "app_id".to_string(),
            Some(MessageListOptions {
                tag: Some("test#test".into()),
                ..Default::default()
            }),
        )
        .await
        .unwrap();

    let requests = mock_server
        .received_requests()
        .await
        .expect("we should have sent a request");

    assert_eq!(1, requests.len());
    assert_eq!(
        Some("with_content=false&tag=test%23test"),
        requests[0].url.query()
    );
}

#[tokio::test]
async fn test_idempotency_key_is_sent_for_create_request() {
    let mock_server = MockServer::start().await;

    let json_body = r#"{"uid":"unique-identifier","name":"My first application","throttleRate":0,"id":"app_1srOrx2ZWZBpBUvZwXKQmoEYga2","createdAt":"2019-08-24T14:15:22Z","updatedAt":"2019-08-24T14:15:22Z","metadata":{"property1":"string","property2":"string"}}"#;
    Mock::given(method("POST"))
        .and(path("/api/v1/app"))
        .respond_with(ResponseTemplate::new(200).set_body_string(json_body))
        .mount(&mock_server)
        .await;

    mock_server
        .svix_client()
        .application()
        .create(ApplicationIn::new("test app".to_string()), None)
        .await
        .unwrap();

    let requests = mock_server
        .received_requests()
        .await
        .expect("we should have sent a request");

    assert_eq!(1, requests.len());
    let idempotency_key = requests[0]
        .headers
        .get("idempotency-key")
        .expect("idempotency-key header should be present");
    assert!(
        idempotency_key.to_str().unwrap().starts_with("auto_"),
        "idempotency key should start with 'auto_', got: {idempotency_key:?}"
    );
}

#[tokio::test]
async fn test_client_provided_idempotency_key_is_not_overridden() {
    let mock_server = MockServer::start().await;

    let json_body = r#"{"uid":"unique-identifier","name":"My first application","throttleRate":0,"id":"app_1srOrx2ZWZBpBUvZwXKQmoEYga2","createdAt":"2019-08-24T14:15:22Z","updatedAt":"2019-08-24T14:15:22Z","metadata":{"property1":"string","property2":"string"}}"#;
    Mock::given(method("POST"))
        .and(path("/api/v1/app"))
        .respond_with(ResponseTemplate::new(200).set_body_string(json_body))
        .mount(&mock_server)
        .await;

    let client_provided_key = "test-key-123";
    mock_server
        .svix_client()
        .application()
        .create(
            ApplicationIn::new("test app".to_string()),
            Some(svix::api::ApplicationCreateOptions {
                idempotency_key: Some(client_provided_key.to_string()),
            }),
        )
        .await
        .unwrap();

    let requests = mock_server
        .received_requests()
        .await
        .expect("we should have sent a request");

    assert_eq!(1, requests.len());
    let idempotency_key = requests[0]
        .headers
        .get("idempotency-key")
        .expect("idempotency-key header should be present");
    assert_eq!(
        client_provided_key,
        idempotency_key.to_str().unwrap(),
        "client provided idempotency key should not be overridden"
    );
}

#[tokio::test]
async fn test_unknown_keys_are_ignored() {
    let mock_server = MockServer::start().await;

    let json_body =
        r#"{"data":[],"done":true,"iterator":null,"prevIterator":null,"extra-key":"ignored"}"#;
    Mock::given(method("GET"))
        .and(path("/api/v1/app"))
        .respond_with(ResponseTemplate::new(200).set_body_string(json_body))
        .expect(1)
        .mount(&mock_server)
        .await;

    mock_server
        .svix_client()
        .application()
        .list(None)
        .await
        .unwrap();

    mock_server.verify().await;
}

#[tokio::test]
async fn test_cmg_with_content_default() {
    let mock_server = MockServer::start().await;

    let app_id = "app_1srOrx2ZWZBpBUvZwXKQmoEYga2";
    let event_type = "user.signup";
    let response_body = json!({
        "channels": null,
        "deliverAt": null,
        "eventId": null,
        "eventType": event_type,
        "id": "msg_2srOrx2ZWZBpBUvZwXKQmoEYga2",
        "payload": { "m": "FILTERED" },
        "tags": null,
        "timestamp": "2026-06-08T09:25:17.864Z"
    });
    Mock::given(method("POST"))
        .and(path(format!("/api/v1/app/{app_id}/msg")))
        .and(query_param("with_content", "false"))
        .respond_with(ResponseTemplate::new(202).set_body_json(response_body))
        .expect(1)
        .mount(&mock_server)
        .await;

    let payload = json!({
        "email": "test@example.com",
        "type": event_type,
        "username": "test_user",
    });
    let response = mock_server
        .svix_client()
        .message()
        .create(
            app_id.to_owned(),
            MessageIn::new(event_type.to_owned(), payload),
            None,
        )
        .await
        .unwrap();

    assert_eq!(response.payload, json!({ "m": "FILTERED" }));
    mock_server.verify().await;
}

const APPLICATION_OUT: &str = r#"{"uid":"unique-identifier","name":"My first application","throttleRate":0,"id":"app_1srOrx2ZWZBpBUvZwXKQmoEYga2","createdAt":"2019-08-24T14:15:22Z","updatedAt":"2019-08-24T14:15:22Z","metadata":{"property1":"string","property2":"string"}}"#;

#[tokio::test]
async fn test_timeout_is_retried() {
    let mock_server = MockServer::start().await;

    // The first request is slower than the client timeout, later ones respond
    // immediately
    Mock::given(method("GET"))
        .and(path("/api/v1/app/app1"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_string(APPLICATION_OUT)
                .set_delay(Duration::from_secs(1)),
        )
        .up_to_n_times(1)
        .with_priority(1)
        .mount(&mock_server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/v1/app/app1"))
        .respond_with(ResponseTemplate::new(200).set_body_string(APPLICATION_OUT))
        .mount(&mock_server)
        .await;

    let svx = Svix::new(
        "token".to_owned(),
        Some(SvixOptions {
            server_url: Some(mock_server.uri()),
            timeout: Some(Duration::from_millis(100)),
            retry_schedule: Some(vec![Duration::from_millis(10)]),
            ..Default::default()
        }),
    );
    svx.application().get("app1".to_owned()).await.unwrap();

    let requests = mock_server.received_requests().await.unwrap();
    assert_eq!(2, requests.len());
    assert_eq!("1", requests[1].headers["svix-retry-count"]);
}

#[tokio::test]
async fn test_connection_error_is_retried() {
    // A server that drops the first connection without responding, and responds
    // normally after
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let server = std::thread::spawn(move || {
        let (first, _) = listener.accept().unwrap();
        drop(first);

        let (mut stream, _) = listener.accept().unwrap();
        let mut request = Vec::new();
        let mut buf = [0; 1024];
        while !request.windows(4).any(|w| w == b"\r\n\r\n") {
            let n = stream.read(&mut buf).unwrap();
            request.extend_from_slice(&buf[..n]);
        }
        write!(
            stream,
            "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
            APPLICATION_OUT.len(),
            APPLICATION_OUT
        )
        .unwrap();
        String::from_utf8(request).unwrap()
    });

    let svx = Svix::new(
        "token".to_owned(),
        Some(SvixOptions {
            server_url: Some(format!("http://{addr}")),
            retry_schedule: Some(vec![Duration::from_millis(10)]),
            ..Default::default()
        }),
    );
    svx.application().get("app1".to_owned()).await.unwrap();

    let retried_request = server.join().unwrap().to_lowercase();
    assert!(retried_request.contains("svix-retry-count: 1\r\n"));
}

#[tokio::test]
async fn test_http_408_request_timeout_is_retried() {
    let mock_server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/api/v1/app/app1"))
        .respond_with(ResponseTemplate::new(408).set_body_string(
            r#"{"code":"REQUEST_TIMEOUT","detail":"Timed out reading request after 10.01s"}"#,
        ))
        .up_to_n_times(1)
        .with_priority(1)
        .mount(&mock_server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/v1/app/app1"))
        .respond_with(ResponseTemplate::new(200).set_body_string(APPLICATION_OUT))
        .mount(&mock_server)
        .await;

    let svx = Svix::new(
        "token".to_owned(),
        Some(SvixOptions {
            server_url: Some(mock_server.uri()),
            retry_schedule: Some(vec![Duration::from_millis(10)]),
            ..Default::default()
        }),
    );
    let app = svx.application().get("app1".to_owned()).await.unwrap();
    assert_eq!(app.id, "app_1srOrx2ZWZBpBUvZwXKQmoEYga2");

    let requests = mock_server.received_requests().await.unwrap();
    assert_eq!(2, requests.len());
    assert!(requests[0].headers.get("svix-retry-count").is_none());
    assert_eq!("1", requests[1].headers["svix-retry-count"]);
}

#[tokio::test]
async fn test_http_423_locked_is_retried() {
    let mock_server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/api/v1/app/app1"))
        .respond_with(ResponseTemplate::new(423).set_body_string(
            r#"{"code":"LOCKED","detail":"Another request is currently in your castle"}"#,
        ))
        .up_to_n_times(1)
        .with_priority(1)
        .mount(&mock_server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/v1/app/app1"))
        .respond_with(ResponseTemplate::new(200).set_body_string(APPLICATION_OUT))
        .mount(&mock_server)
        .await;

    let svx = Svix::new(
        "token".to_owned(),
        Some(SvixOptions {
            server_url: Some(mock_server.uri()),
            retry_schedule: Some(vec![Duration::from_millis(10)]),
            ..Default::default()
        }),
    );
    let app = svx.application().get("app1".to_owned()).await.unwrap();
    assert_eq!(app.id, "app_1srOrx2ZWZBpBUvZwXKQmoEYga2");

    let requests = mock_server.received_requests().await.unwrap();
    assert_eq!(2, requests.len());
    assert!(requests[0].headers.get("svix-retry-count").is_none());
    assert_eq!("1", requests[1].headers["svix-retry-count"]);
}

#[tokio::test]
async fn test_http_409_conflict_is_not_retried() {
    let mock_server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/api/v1/app/app1"))
        .respond_with(ResponseTemplate::new(409).set_body_string(
            r#"{"code":"CONFLICT","detail":"Sorry, someone else already ate this cake"}"#,
        ))
        .expect(1)
        .mount(&mock_server)
        .await;

    let svx = Svix::new(
        "token".to_owned(),
        Some(SvixOptions {
            server_url: Some(mock_server.uri()),
            retry_schedule: Some(vec![Duration::from_millis(10)]),
            ..Default::default()
        }),
    );
    let err = svx
        .application()
        .get("app1".to_owned())
        .await
        .expect_err("409 must fail the call");
    match err {
        Error::Http(http_err) => assert_eq!(http_err.status.as_u16(), 409),
        other => panic!("expected HTTP 409, got {other:?}"),
    }
    mock_server.verify().await;
}

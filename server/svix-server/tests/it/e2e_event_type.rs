// SPDX-FileCopyrightText: © 2022 Svix Authors
// SPDX-License-Identifier: MIT

use std::collections::HashSet;

use reqwest::StatusCode;
use serde::de::IgnoredAny;
use svix_server::{
    core::types::{ApplicationId, EventTypeName, FeatureFlag, FeatureFlagSet},
    db::models::eventtype::Schema,
    v1::{
        endpoints::{
            application::ApplicationOut,
            event_type::{EventTypeIn, EventTypeOut},
        },
        utils::ListResponse,
    },
};
use wiremock::{Mock, MockServer, ResponseTemplate, matchers};

use crate::utils::{
    common_calls::{app_portal_access, application_in, common_test_list, event_type_in},
    start_svix_server,
};

#[tokio::test]
async fn test_patch() {
    let (client, _jh) = start_svix_server().await;

    let et: EventTypeOut = client
        .post(
            "api/v1/event-type/",
            event_type_in(
                "test-event-type",
                serde_json::json!({
                    "1": {
                        "type": "object",
                        "title": "Longitude and Latitude Values",
                        "description": "A geographical coordinate.",
                        "required": ["latitude", "longitude"],
                        "properties": {
                        "latitude": {"type": "number", "minimum": -90, "maximum": 90},
                        "longitude": {"type": "number", "minimum": -180, "maximum": 180},
                        },
                    }
                }),
            )
            .unwrap(),
            StatusCode::CREATED,
        )
        .await
        .unwrap();

    // Test that PUT with invalid ID creates an event type
    let _: EventTypeOut = client
        .put(
            "api/v1/event-type/fake-id/",
            event_type_in("test-event-type", None).unwrap(),
            StatusCode::CREATED,
        )
        .await
        .unwrap();

    // Test that description may be set while the rest are omitted
    let _: EventTypeOut = client
        .patch(
            &format!("api/v1/event-type/{}/", et.name),
            serde_json::json!({
                "description": "updated_description",
            }),
            StatusCode::OK,
        )
        .await
        .unwrap();

    // Assert that the change was made
    let out = client
        .get::<EventTypeOut>(&format!("api/v1/event-type/{}/", et.name), StatusCode::OK)
        .await
        .unwrap();
    assert_eq!(out.description, "updated_description".to_owned());

    // Assert the other fields remain unchanged
    assert_eq!(out.deleted, et.deleted);
    assert_eq!(out.schemas, et.schemas);

    // Test that schemas may be set while the rest are omitted
    let _: EventTypeOut = client
        .patch(
            &format!("api/v1/event-type/{}/", et.name),
            serde_json::json!({
                "schemas": {},
            }),
            StatusCode::OK,
        )
        .await
        .unwrap();

    // Assert that the change was made
    let out = client
        .get::<EventTypeOut>(&format!("api/v1/event-type/{}/", et.name), StatusCode::OK)
        .await
        .unwrap();

    assert_eq!(out.schemas, Some(Schema::default()));

    // Assert the other fields remain unchanged
    assert_eq!(out.deleted, et.deleted);
    assert_eq!(out.description, "updated_description".to_owned());

    // Test that schemas may be unset while the rest are omitted
    let _: EventTypeOut = client
        .patch(
            &format!("api/v1/event-type/{}/", et.name),
            serde_json::json!({
                "schemas": null,
            }),
            StatusCode::OK,
        )
        .await
        .unwrap();

    // Assert that the change was made
    let out = client
        .get::<EventTypeOut>(&format!("api/v1/event-type/{}/", et.name), StatusCode::OK)
        .await
        .unwrap();

    assert_eq!(out.schemas, None);

    // Assert the other fields remain unchanged
    assert_eq!(out.deleted, et.deleted);
    assert_eq!(out.description, "updated_description".to_owned());

    // Test that deleted may be set while the rest are omitted
    let _: EventTypeOut = client
        .patch(
            &format!("api/v1/event-type/{}/", et.name),
            serde_json::json!({
                "archived": true,
            }),
            StatusCode::OK,
        )
        .await
        .unwrap();

    // Assert that the change was made
    let out = client
        .get::<EventTypeOut>(&format!("api/v1/event-type/{}/", et.name), StatusCode::OK)
        .await
        .unwrap();

    assert!(out.deleted);

    // Assert the other fields remain unchanged
    assert_eq!(out.schemas, None);
    assert_eq!(out.description, "updated_description".to_owned());
}

#[tokio::test]
async fn test_event_type_create_read_list() {
    let (client, _jh) = start_svix_server().await;

    let et: EventTypeOut = client
        .post(
            "api/v1/event-type/",
            event_type_in("test-event-type", None).unwrap(),
            StatusCode::CREATED,
        )
        .await
        .unwrap();

    assert_eq!(
        client
            .get::<EventTypeOut>(&format!("api/v1/event-type/{}/", et.name), StatusCode::OK)
            .await
            .unwrap(),
        et
    );

    let list: ListResponse<EventTypeOut> = client
        .get("api/v1/event-type/?with_content=true", StatusCode::OK)
        .await
        .unwrap();
    assert_eq!(list.data.len(), 1);
    assert!(list.data.contains(&et));

    let list: ListResponse<EventTypeOut> = client
        .get("api/v1/event-type/", StatusCode::OK)
        .await
        .unwrap();
    assert_eq!(list.data.len(), 1);
    assert!(list.data.contains(&EventTypeOut {
        schemas: None,
        ..et
    }));
}

#[tokio::test]
async fn test_event_type_feature_flags() {
    let (client, _jh) = start_svix_server().await;

    let feature = FeatureFlag("foo-feature".into());
    let another_feature = FeatureFlag("bar-feature".into());
    let (features, other_features, union) = {
        let mut s1 = HashSet::new();
        s1.insert(feature.clone());
        let mut s2 = HashSet::new();
        s2.insert(another_feature);
        let union: FeatureFlagSet = s1.union(&s2).cloned().collect();

        (s1, s2, union)
    };

    let et: EventTypeOut = client
        .post(
            "api/v1/event-type/",
            EventTypeIn {
                name: EventTypeName("event-type-with-flag".to_owned()),
                description: "test-event-description".to_owned(),
                deleted: false,
                deprecated: false,
                schemas: None,
                feature_flag: Some(feature),
                feature_flags: None,
                feature_flags_query: None,
            },
            StatusCode::CREATED,
        )
        .await
        .unwrap();

    let _: EventTypeOut = client
        .post(
            "api/v1/event-type/",
            EventTypeIn {
                name: EventTypeName("no-flag-event".to_owned()),
                description: "test-event-description".to_owned(),
                deleted: false,
                deprecated: false,
                schemas: None,
                feature_flag: None,
                feature_flags: None,
                feature_flags_query: None,
            },
            StatusCode::CREATED,
        )
        .await
        .unwrap();

    let app: ApplicationId = client
        .post::<_, ApplicationOut>(
            "api/v1/app/",
            application_in("TEST_APP_NAME"),
            StatusCode::CREATED,
        )
        .await
        .unwrap()
        .id;

    let path = format!("api/v1/event-type/{}/", et.name);

    for (flag_set, should_see) in [
        (FeatureFlagSet::default(), false),
        (other_features, false),
        (union.clone(), true),
        (features.clone(), true),
    ] {
        let client = app_portal_access(&client, &app, flag_set).await;

        let list: ListResponse<EventTypeOut> = client
            .get("api/v1/event-type/", StatusCode::OK)
            .await
            .unwrap();

        if should_see {
            // If the client is expected to see both event types it should be able to retrieve it
            let got_et: EventTypeOut = client.get(&path, StatusCode::OK).await.unwrap();
            assert_eq!(et, got_et);

            // ... and see it in the list.
            assert_eq!(list.data.len(), 2);
            assert!(list.data.contains(&et));
        } else {
            // If the client is not supposed to see it it shouldn't be able to retrieve it
            let _: IgnoredAny = client.get(&path, StatusCode::NOT_FOUND).await.unwrap();

            // ... and it shouldn't be in the list.
            assert_eq!(list.data.len(), 1);
            assert!(!list.data.contains(&et));
        };
    }
}

#[tokio::test]
async fn test_list() {
    let (client, _jh) = start_svix_server().await;

    common_test_list::<EventTypeOut, EventTypeIn>(
        &client,
        "api/v1/event-type/",
        |i| event_type_in(&format!("test-event-type-{i}"), None).unwrap(),
        true,
        false,
    )
    .await
    .unwrap();
}

#[tokio::test]
async fn test_schema() {
    let (client, _jh) = start_svix_server().await;
    let _: serde_json::Value = client
        .post(
            "api/v1/event-type/",
            serde_json::json!({
                            "name": "bad-schema",
                            "description": "I have a bad schema",
                            "schemas": {
                                "1": {"readOnly": 15},
                            },
            }),
            StatusCode::UNPROCESSABLE_ENTITY,
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn test_schema_external_http_ref_is_not_fetched() {
    let (client, _jh) = start_svix_server().await;

    let canary_server = MockServer::start().await;
    Mock::given(matchers::any())
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(serde_json::json!({ "secret": "http-canary" })),
        )
        .expect(0)
        .mount(&canary_server)
        .await;
    let external_uri = format!("{}/schema.json", canary_server.uri());
    let schemas = serde_json::json!({
        "1": {
            "type": "object",
            "properties": { "a": { "$ref": format!("{external_uri}#/secret") } },
        },
    });

    let _: IgnoredAny = client
        .post(
            "api/v1/event-type/",
            event_type_in("existing", None).unwrap(),
            StatusCode::CREATED,
        )
        .await
        .unwrap();

    let bodies: [serde_json::Value; 3] = [
        client
            .post(
                "api/v1/event-type/",
                serde_json::json!({ "name": "external-ref", "description": "x", "schemas": schemas }),
                StatusCode::UNPROCESSABLE_ENTITY,
            )
            .await
            .unwrap(),
        client
            .put(
                "api/v1/event-type/existing/",
                serde_json::json!({ "description": "x", "schemas": schemas }),
                StatusCode::UNPROCESSABLE_ENTITY,
            )
            .await
            .unwrap(),
        client
            .patch(
                "api/v1/event-type/existing/",
                serde_json::json!({ "schemas": schemas }),
                StatusCode::UNPROCESSABLE_ENTITY,
            )
            .await
            .unwrap(),
    ];
    for body in bodies {
        assert_external_ref_rejected(&body, &external_uri);
    }

    canary_server.verify().await;
}

#[tokio::test]
async fn test_schema_external_file_ref_is_not_read() {
    let (client, _jh) = start_svix_server().await;

    let openapi_path =
        std::fs::canonicalize(concat!(env!("CARGO_MANIFEST_DIR"), "/../openapi.json")).unwrap();
    let file_uri = format!("file://{}", openapi_path.display());

    let body: serde_json::Value = client
        .post(
            "api/v1/event-type/",
            serde_json::json!({
                "name": "external-ref",
                "description": "x",
                "schemas": {
                    "1": {
                        "type": "object",
                        "properties": { "a": { "$ref": format!("{file_uri}#/openapi") } },
                    },
                },
            }),
            StatusCode::UNPROCESSABLE_ENTITY,
        )
        .await
        .unwrap();
    assert_external_ref_rejected(&body, &file_uri);
}

#[tokio::test]
async fn test_schema_internal_ref_ok() {
    let (client, _jh) = start_svix_server().await;

    let _: IgnoredAny = client
        .post(
            "api/v1/event-type/",
            event_type_in(
                "internal-ref",
                serde_json::json!({
                    "1": {
                        "definitions": { "id": { "type": "string" } },
                        "type": "object",
                        "properties": { "a": { "$ref": "#/definitions/id" } },
                    },
                }),
            )
            .unwrap(),
            StatusCode::CREATED,
        )
        .await
        .unwrap();
}

#[track_caller]
fn assert_external_ref_rejected(body: &serde_json::Value, uri: &str) {
    assert_eq!(body["detail"][0]["type"], "value_error", "{body}");
    assert_eq!(
        body["detail"][0]["loc"],
        serde_json::json!(["body", "schemas"]),
        "{body}"
    );
    let msg = body["detail"][0]["msg"].as_str().unwrap();
    assert!(
        msg.contains(&format!("external `$ref` is not allowed: {uri}")),
        "{msg}"
    );
}

/// Svix Server OSS does not support array value filters, so it must reject
/// `featureFlagsQuery` instead of ignoring it.
#[tokio::test]
async fn test_event_type_feature_flags_query_is_rejected() {
    let (client, _jh) = start_svix_server().await;

    let _: IgnoredAny = client
        .post(
            "api/v1/event-type/",
            serde_json::json!({
                "name": "feature-flags-query",
                "description": "test-event-description",
                "featureFlagsQuery": "foo-feature",
            }),
            StatusCode::UNPROCESSABLE_ENTITY,
        )
        .await
        .unwrap();

    let _: EventTypeOut = client
        .post(
            "api/v1/event-type/",
            event_type_in("feature-flags-query", None).unwrap(),
            StatusCode::CREATED,
        )
        .await
        .unwrap();

    let _: IgnoredAny = client
        .put(
            "api/v1/event-type/feature-flags-query/",
            serde_json::json!({
                "description": "test-event-description",
                "featureFlagsQuery": "foo-feature",
            }),
            StatusCode::UNPROCESSABLE_ENTITY,
        )
        .await
        .unwrap();

    let _: IgnoredAny = client
        .patch(
            "api/v1/event-type/feature-flags-query/",
            serde_json::json!({ "featureFlagsQuery": "foo-feature" }),
            StatusCode::UNPROCESSABLE_ENTITY,
        )
        .await
        .unwrap();

    // A null value sets no filter, so the server accepts it.
    let _: IgnoredAny = client
        .patch(
            "api/v1/event-type/feature-flags-query/",
            serde_json::json!({ "featureFlagsQuery": null }),
            StatusCode::OK,
        )
        .await
        .unwrap();
}

/// Svix Server OSS stores one feature flag per event type, but it accepts
/// `featureFlags` with at most one item, for compatibility with the libs.
#[tokio::test]
async fn test_event_type_feature_flags_set() {
    let (client, _jh) = start_svix_server().await;

    let flag = FeatureFlag("foo-feature".into());
    let flag_set = FeatureFlagSet::from([flag.clone()]);

    // Create with `featureFlags`. The response has the flag in both fields.
    let et: EventTypeOut = client
        .post(
            "api/v1/event-type/",
            serde_json::json!({
                "name": "flags-set",
                "description": "test-event-description",
                "featureFlags": ["foo-feature"],
            }),
            StatusCode::CREATED,
        )
        .await
        .unwrap();
    assert_eq!(et.feature_flag, Some(flag.clone()));
    assert_eq!(et.feature_flags, Some(flag_set.clone()));

    // More than one flag is not supported.
    let _: IgnoredAny = client
        .post(
            "api/v1/event-type/",
            serde_json::json!({
                "name": "flags-too-many",
                "description": "test-event-description",
                "featureFlags": ["foo-feature", "bar-feature"],
            }),
            StatusCode::UNPROCESSABLE_ENTITY,
        )
        .await
        .unwrap();

    // `featureFlag` and `featureFlags` must agree.
    let _: IgnoredAny = client
        .post(
            "api/v1/event-type/",
            serde_json::json!({
                "name": "flags-conflict",
                "description": "test-event-description",
                "featureFlag": "bar-feature",
                "featureFlags": ["foo-feature"],
            }),
            StatusCode::UNPROCESSABLE_ENTITY,
        )
        .await
        .unwrap();

    // Patch with `featureFlags: null` removes the flag.
    let et: EventTypeOut = client
        .patch(
            "api/v1/event-type/flags-set/",
            serde_json::json!({ "featureFlags": null }),
            StatusCode::OK,
        )
        .await
        .unwrap();
    assert_eq!(et.feature_flag, None);
    assert_eq!(et.feature_flags, None);

    // Patch with `featureFlags` sets the flag again.
    let et: EventTypeOut = client
        .patch(
            "api/v1/event-type/flags-set/",
            serde_json::json!({ "featureFlags": ["foo-feature"] }),
            StatusCode::OK,
        )
        .await
        .unwrap();
    assert_eq!(et.feature_flags, Some(flag_set.clone()));

    // A patch that sets only `featureFlag` still works.
    let et: EventTypeOut = client
        .patch(
            "api/v1/event-type/flags-set/",
            serde_json::json!({ "featureFlag": "bar-feature" }),
            StatusCode::OK,
        )
        .await
        .unwrap();
    assert_eq!(et.feature_flag, Some(FeatureFlag("bar-feature".into())));

    // Update with an empty `featureFlags` set removes the flag.
    let et: EventTypeOut = client
        .put(
            "api/v1/event-type/flags-set/",
            serde_json::json!({
                "description": "test-event-description",
                "featureFlags": [],
            }),
            StatusCode::OK,
        )
        .await
        .unwrap();
    assert_eq!(et.feature_flag, None);
    assert_eq!(et.feature_flags, None);

    let _: IgnoredAny = client
        .patch(
            "api/v1/event-type/flags-set/",
            serde_json::json!({ "featureFlags": ["foo-feature", "bar-feature"] }),
            StatusCode::UNPROCESSABLE_ENTITY,
        )
        .await
        .unwrap();
}

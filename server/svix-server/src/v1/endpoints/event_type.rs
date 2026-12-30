// SPDX-FileCopyrightText: © 2022 Svix Authors
// SPDX-License-Identifier: MIT

use std::collections::HashMap;

use aide::axum::{
    ApiRouter,
    routing::{get, get_with, post, post_with},
};
use axum::{
    Json,
    extract::{Path, State},
    response::NoContent,
};
use chrono::{DateTime, Utc};
use schemars::JsonSchema;
use sea_orm::{ActiveValue::Set, entity::prelude::*};
use serde::{Deserialize, Serialize};
use svix_server_derive::{ModelIn, ModelOut, aide_annotate};
use validator::{Validate, ValidationError};

use crate::{
    AppState,
    core::{
        permissions,
        types::{EventTypeName, FeatureFlag, FeatureFlagSet},
    },
    db::models::eventtype,
    error::{HttpError, Result, http_error_on_conflict},
    v1::utils::{
        EventTypeNamePath, IteratorDirection, JsonStatus, JsonStatusUpsert, ListResponse, ModelIn,
        ModelOut, Ordering, Pagination, PaginationLimit, ReversibleIterator, ValidatedJson,
        ValidatedQuery, api_not_available_in_oss, api_not_available_in_oss_docs, apply_pagination,
        openapi_tag,
        patch::{
            UnrequiredField, UnrequiredNullableField, patch_field_non_nullable,
            patch_field_nullable,
        },
        validate_array_value_filter_unsupported,
        validate_array_value_filter_unsupported_unrequired, validate_no_control_characters,
        validate_no_control_characters_unrequired, validation_error,
    },
};

fn example_event_archived() -> bool {
    false
}

fn event_type_description_example() -> &'static str {
    "A user has signed up"
}

fn event_type_versioned_schemas_example() -> serde_json::Value {
    serde_json::json!({ "1": eventtype::schema_example() })
}

/// Svix Server OSS stores at most one feature flag per event type.
const FEATURE_FLAGS_TOO_MANY: &str =
    "Svix Server OSS supports at most one feature flag per event type.";
const FEATURE_FLAGS_CONFLICT: &str =
    "featureFlag and featureFlags must have the same value if both are set.";

/// Returns the one feature flag in `feature_flags`, or `None` if the set is empty.
///
/// Validation makes sure that the set has at most one item.
fn single_feature_flag(feature_flags: &FeatureFlagSet) -> Option<FeatureFlag> {
    feature_flags.iter().next().cloned()
}

/// Validates the `featureFlag` and `featureFlags` values of a request.
///
/// For both arguments, `None` means that the request does not set the field, and
/// `Some(None)` means that the request sets the field to no flag.
fn validate_feature_flags(
    feature_flag: Option<Option<&FeatureFlag>>,
    feature_flags: Option<Option<&FeatureFlagSet>>,
) -> std::result::Result<(), ValidationError> {
    let Some(feature_flags) = feature_flags else {
        return Ok(());
    };
    if feature_flags.is_some_and(|flags| flags.len() > 1) {
        return Err(validation_error(
            Some("feature_flags"),
            Some(FEATURE_FLAGS_TOO_MANY),
        ));
    }
    match feature_flag {
        Some(feature_flag)
            if feature_flag.cloned() != feature_flags.and_then(single_feature_flag) =>
        {
            Err(validation_error(
                Some("feature_flags"),
                Some(FEATURE_FLAGS_CONFLICT),
            ))
        }
        _ => Ok(()),
    }
}

fn validate_event_type_in(et: &EventTypeIn) -> std::result::Result<(), ValidationError> {
    validate_feature_flags(
        et.feature_flag.as_ref().map(Some),
        et.feature_flags.as_ref().map(Some),
    )
}

fn validate_event_type_update(et: &EventTypeUpdate) -> std::result::Result<(), ValidationError> {
    validate_feature_flags(
        et.feature_flag.as_ref().map(Some),
        et.feature_flags.as_ref().map(Some),
    )
}

fn validate_event_type_patch(et: &EventTypePatch) -> std::result::Result<(), ValidationError> {
    fn requested<T>(field: &UnrequiredNullableField<T>) -> Option<Option<&T>> {
        match field {
            UnrequiredNullableField::Absent => None,
            UnrequiredNullableField::None => Some(None),
            UnrequiredNullableField::Some(v) => Some(Some(v)),
        }
    }
    validate_feature_flags(requested(&et.feature_flag), requested(&et.feature_flags))
}

/// Returns the feature flag to store for a create or update request.
///
/// If the request sets `featureFlags`, it has precedence over `featureFlag`.
fn resolve_feature_flag(
    feature_flag: Option<FeatureFlag>,
    feature_flags: Option<FeatureFlagSet>,
) -> Option<FeatureFlag> {
    match feature_flags {
        Some(feature_flags) => single_feature_flag(&feature_flags),
        None => feature_flag,
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Validate, ModelIn, JsonSchema)]
#[serde(rename_all = "camelCase")]
#[validate(schema(function = "validate_event_type_in"))]
pub struct EventTypeIn {
    #[validate(nested)]
    pub name: EventTypeName,
    #[validate(custom(function = "validate_no_control_characters"))]
    #[schemars(example = "event_type_description_example")]
    pub description: String,
    #[serde(default, rename = "archived")]
    #[schemars(example = "example_event_archived")]
    pub deleted: bool,
    #[serde(default)]
    pub deprecated: bool,
    /// The schema for the event type for a specific version as a JSON schema.
    #[validate(custom(function = "eventtype::Schema::validate"))]
    #[schemars(example = "event_type_versioned_schemas_example")]
    pub schemas: Option<eventtype::Schema>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub feature_flag: Option<FeatureFlag>,
    /// The feature flags of the event type.
    ///
    /// Svix Server OSS supports at most one feature flag per event type.
    /// If you also set `featureFlag`, it must have the same value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(length(max = 1))]
    pub feature_flags: Option<FeatureFlagSet>,
    /// Array value filter for feature flags.
    ///
    /// This field currently exists only for compatibility with the Svix Cloud API.
    /// Svix Server OSS rejects requests that set it.
    /// If you want array value filters in Svix Server OSS, please open an issue.
    #[validate(custom(function = "validate_array_value_filter_unsupported"))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub feature_flags_query: Option<String>,
}

// FIXME: This can and should be a derive macro
impl ModelIn for EventTypeIn {
    type ActiveModel = eventtype::ActiveModel;

    fn update_model(self, model: &mut Self::ActiveModel) {
        let EventTypeIn {
            name,
            description,
            deleted,
            schemas,
            feature_flag,
            feature_flags,
            feature_flags_query: _,
            deprecated,
        } = self;

        model.name = Set(name);
        model.description = Set(description);
        model.deleted = Set(deleted);
        model.schemas = Set(schemas);
        model.feature_flag = Set(resolve_feature_flag(feature_flag, feature_flags));
        model.deprecated = Set(deprecated);
    }
}

#[derive(Clone, Debug, PartialEq, Deserialize, Validate, ModelIn, JsonSchema)]
#[serde(rename_all = "camelCase")]
#[validate(schema(function = "validate_event_type_update"))]
struct EventTypeUpdate {
    #[validate(custom(function = "validate_no_control_characters"))]
    #[schemars(example = "event_type_description_example")]
    description: String,
    #[serde(default, rename = "archived")]
    #[schemars(example = "example_event_archived")]
    deleted: bool,
    #[serde(default)]
    deprecated: bool,
    /// The schema for the event type for a specific version as a JSON schema.
    #[validate(custom(function = "eventtype::Schema::validate"))]
    #[schemars(example = "event_type_versioned_schemas_example")]
    schemas: Option<eventtype::Schema>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    feature_flag: Option<FeatureFlag>,
    /// The feature flags of the event type.
    ///
    /// Svix Server OSS supports at most one feature flag per event type.
    /// If you also set `featureFlag`, it must have the same value.
    #[serde(default)]
    #[schemars(length(max = 1))]
    feature_flags: Option<FeatureFlagSet>,
    /// Array value filter for feature flags.
    ///
    /// This field currently exists only for compatibility with the Svix Cloud API.
    /// Svix Server OSS rejects requests that set it.
    /// If you want array value filters in Svix Server OSS, please open an issue.
    #[validate(custom(function = "validate_array_value_filter_unsupported"))]
    #[serde(default)]
    feature_flags_query: Option<String>,
}

// FIXME: This can and should be a derive macro
impl ModelIn for EventTypeUpdate {
    type ActiveModel = eventtype::ActiveModel;

    fn update_model(self, model: &mut Self::ActiveModel) {
        let EventTypeUpdate {
            description,
            deleted,
            deprecated,
            schemas,
            feature_flag,
            feature_flags,
            feature_flags_query: _,
        } = self;

        model.description = Set(description);
        model.deleted = Set(deleted);
        model.deprecated = Set(deprecated);
        model.schemas = Set(schemas);
        model.feature_flag = Set(resolve_feature_flag(feature_flag, feature_flags));
    }
}

#[derive(Deserialize, ModelIn, Serialize, Validate, JsonSchema)]
#[serde(rename_all = "camelCase")]
#[validate(schema(function = "validate_event_type_patch"))]
struct EventTypePatch {
    #[serde(default, skip_serializing_if = "UnrequiredField::is_absent")]
    #[validate(custom(function = "validate_no_control_characters_unrequired"))]
    description: UnrequiredField<String>,

    #[serde(
        default,
        rename = "archived",
        skip_serializing_if = "UnrequiredField::is_absent"
    )]
    deleted: UnrequiredField<bool>,

    #[serde(default, skip_serializing_if = "UnrequiredField::is_absent")]
    deprecated: UnrequiredField<bool>,

    #[serde(default, skip_serializing_if = "UnrequiredNullableField::is_absent")]
    #[validate(custom(function = "validate_schemas_unrequired"))]
    schemas: UnrequiredNullableField<eventtype::Schema>,

    #[serde(default, skip_serializing_if = "UnrequiredNullableField::is_absent")]
    feature_flag: UnrequiredNullableField<FeatureFlag>,
    /// The feature flags of the event type.
    ///
    /// Svix Server OSS supports at most one feature flag per event type.
    /// If you also set `featureFlag`, it must have the same value.
    #[serde(default, skip_serializing_if = "UnrequiredNullableField::is_absent")]
    #[schemars(length(max = 1))]
    feature_flags: UnrequiredNullableField<FeatureFlagSet>,
    /// Array value filter for feature flags.
    ///
    /// This field currently exists only for compatibility with the Svix Cloud API.
    /// Svix Server OSS rejects requests that set it.
    /// If you want array value filters in Svix Server OSS, please open an issue.
    #[validate(custom(function = "validate_array_value_filter_unsupported_unrequired"))]
    #[serde(default, skip_serializing_if = "UnrequiredNullableField::is_absent")]
    feature_flags_query: UnrequiredNullableField<String>,
}

fn validate_schemas_unrequired(
    schemas: &UnrequiredNullableField<eventtype::Schema>,
) -> std::result::Result<(), validator::ValidationError> {
    match schemas {
        UnrequiredNullableField::Some(schemas) => schemas.validate(),
        UnrequiredNullableField::Absent | UnrequiredNullableField::None => Ok(()),
    }
}

impl ModelIn for EventTypePatch {
    type ActiveModel = eventtype::ActiveModel;

    fn update_model(self, model: &mut Self::ActiveModel) {
        let EventTypePatch {
            description,
            deleted,
            deprecated,
            schemas,
            feature_flag,
            feature_flags,
            feature_flags_query: _,
        } = self;

        // If the request sets `featureFlags`, it has precedence over `featureFlag`.
        let feature_flag = match feature_flags {
            UnrequiredNullableField::Absent => feature_flag,
            UnrequiredNullableField::None => UnrequiredNullableField::None,
            UnrequiredNullableField::Some(feature_flags) => {
                match single_feature_flag(&feature_flags) {
                    Some(feature_flag) => UnrequiredNullableField::Some(feature_flag),
                    None => UnrequiredNullableField::None,
                }
            }
        };

        patch_field_non_nullable!(model, description);
        patch_field_non_nullable!(model, deleted);
        patch_field_non_nullable!(model, deprecated);
        patch_field_nullable!(model, schemas);
        patch_field_nullable!(model, feature_flag);
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ModelOut, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct EventTypeOut {
    pub name: EventTypeName,
    #[schemars(example = "event_type_description_example")]
    pub description: String,
    #[serde(rename = "archived")]
    #[schemars(example = "example_event_archived", default = "example_event_archived")]
    pub deleted: bool,
    pub deprecated: bool,
    /// The schema for the event type for a specific version as a JSON schema.
    #[schemars(example = "event_type_versioned_schemas_example")]
    pub schemas: Option<eventtype::Schema>,

    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub feature_flag: Option<FeatureFlag>,
    /// The feature flags of the event type.
    ///
    /// Svix Server OSS supports at most one feature flag per event type, so this
    /// field has the same flag as `featureFlag`.
    #[serde(default)]
    pub feature_flags: Option<FeatureFlagSet>,
    /// Array value filter for feature flags.
    ///
    /// This field currently exists only for compatibility with the Svix Cloud API.
    /// If you want array value filters in Svix Server OSS, please open an issue.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub feature_flags_query: Option<String>,
    /// The event type group's name.
    ///
    /// This field currently exists only for compatibility with the Svix Cloud API.
    /// If you want event type groups in Svix Server OSS, please open an issue.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group_name: Option<String>,
    /// Translated descriptions keyed by BCP 47 language tag.
    ///
    /// This field currently exists only for compatibility with the Svix Cloud API.
    /// If you want translated descriptions in Svix Server OSS, please open an issue.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description_translations: Option<HashMap<String, String>>,
}

impl EventTypeOut {
    fn without_payload(model: eventtype::Model) -> Self {
        Self {
            schemas: None,
            ..model.into()
        }
    }
}

// FIXME: This can and should be a derive macro
impl From<eventtype::Model> for EventTypeOut {
    fn from(model: eventtype::Model) -> Self {
        Self {
            name: model.name,
            description: model.description,
            deleted: model.deleted,
            deprecated: model.deprecated,
            schemas: model.schemas,
            feature_flags: model
                .feature_flag
                .clone()
                .map(|feature_flag| FeatureFlagSet::from([feature_flag])),
            feature_flag: model.feature_flag,
            feature_flags_query: None,
            group_name: None,
            description_translations: None,

            created_at: model.created_at.into(),
            updated_at: model.updated_at.into(),
        }
    }
}

#[derive(Debug, Deserialize, Validate, JsonSchema)]
pub struct ListFetchQueryParams {
    /// When `true` archived (deleted but not expunged) items are included in the response
    #[serde(default)]
    pub include_archived: bool,
    /// When `true` the full item (including the schema) is included in the response
    #[serde(default)]
    pub with_content: bool,
}

/// Return the list of event types.
#[aide_annotate(op_id = "v1.event-type.list")]
async fn list_event_types(
    State(AppState { ref db, .. }): State<AppState>,
    ValidatedQuery(pagination): ValidatedQuery<Pagination<ReversibleIterator<EventTypeName>>>,
    fetch_options: ValidatedQuery<ListFetchQueryParams>,
    permissions::ReadAll {
        org_id,
        feature_flags,
        ..
    }: permissions::ReadAll,
) -> Result<Json<ListResponse<EventTypeOut>>> {
    let PaginationLimit(limit) = pagination.limit;
    let iterator = pagination.iterator;
    let iter_direction = iterator
        .as_ref()
        .map_or(IteratorDirection::Normal, |iter| iter.direction());

    let mut query = eventtype::Entity::secure_find(org_id);

    if !fetch_options.include_archived {
        query = query.filter(eventtype::Column::Deleted.eq(false));
    }

    if let permissions::AllowedFeatureFlags::Some(flags) = feature_flags {
        query = eventtype::Entity::filter_feature_flags(query, flags);
    }

    let query = apply_pagination(
        query,
        eventtype::Column::Name,
        limit,
        iterator,
        Ordering::Ascending,
    );

    Ok(Json(EventTypeOut::list_response(
        query
            .all(db)
            .await?
            .into_iter()
            .map(|x| {
                if !fetch_options.with_content {
                    EventTypeOut::without_payload(x)
                } else {
                    x.into()
                }
            })
            .collect(),
        limit as usize,
        iter_direction,
    )))
}

/// Create new or unarchive existing event type.
///
/// Unarchiving an event type will allow endpoints to filter on it and messages to be sent with it.
/// Endpoints filtering on the event type before archival will continue to filter on it.
/// This operation does not preserve the description and schemas.
#[aide_annotate(op_id = "v1.event-type.create")]
async fn create_event_type(
    State(AppState { ref db, .. }): State<AppState>,
    permissions::Organization { org_id }: permissions::Organization,
    ValidatedJson(data): ValidatedJson<EventTypeIn>,
) -> Result<JsonStatus<201, EventTypeOut>> {
    let evtype = eventtype::Entity::secure_find_by_name(org_id.clone(), data.name.to_owned())
        .one(db)
        .await?;
    let ret = match evtype {
        Some(evtype) => {
            if evtype.deleted {
                let mut evtype: eventtype::ActiveModel = evtype.into();
                evtype.deleted = Set(false);
                data.update_model(&mut evtype);
                evtype.update(db).await?
            } else {
                return Err(HttpError::conflict(
                    Some("event_type_exists".to_owned()),
                    Some("An event_type with this name already exists".to_owned()),
                )
                .into());
            }
        }
        None => {
            let evtype = eventtype::ActiveModel {
                org_id: Set(org_id),
                ..data.into()
            };
            evtype.insert(db).await.map_err(http_error_on_conflict)?
        }
    };
    Ok(JsonStatus(ret.into()))
}

/// Get an event type.
#[aide_annotate(op_id = "v1.event-type.get")]
async fn get_event_type(
    State(AppState { ref db, .. }): State<AppState>,
    Path(EventTypeNamePath { event_type_name }): Path<EventTypeNamePath>,
    permissions::ReadAll {
        org_id,
        feature_flags,
        ..
    }: permissions::ReadAll,
) -> Result<Json<EventTypeOut>> {
    let mut query = eventtype::Entity::secure_find_by_name(org_id, event_type_name);
    if let permissions::AllowedFeatureFlags::Some(flags) = feature_flags {
        query = eventtype::Entity::filter_feature_flags(query, flags);
    }
    let evtype = query
        .one(db)
        .await?
        .ok_or_else(|| HttpError::not_found(None, None))?;

    Ok(Json(evtype.into()))
}

/// Update an event type.
#[aide_annotate(op_id = "v1.event-type.update")]
async fn update_event_type(
    State(AppState { ref db, .. }): State<AppState>,
    Path(EventTypeNamePath { event_type_name }): Path<EventTypeNamePath>,
    permissions::Organization { org_id }: permissions::Organization,
    ValidatedJson(data): ValidatedJson<EventTypeUpdate>,
) -> Result<JsonStatusUpsert<EventTypeOut>> {
    let evtype = eventtype::Entity::secure_find_by_name(org_id.clone(), event_type_name.clone())
        .one(db)
        .await?;

    match evtype {
        Some(evtype) => {
            let mut evtype: eventtype::ActiveModel = evtype.into();
            data.update_model(&mut evtype);
            let ret = evtype.update(db).await.map_err(http_error_on_conflict)?;

            Ok(JsonStatusUpsert::Updated(ret.into()))
        }
        None => {
            let ret = eventtype::ActiveModel {
                org_id: Set(org_id),
                name: Set(event_type_name),
                ..data.into()
            }
            .insert(db)
            .await
            .map_err(http_error_on_conflict)?;

            Ok(JsonStatusUpsert::Created(ret.into()))
        }
    }
}

/// Partially update an event type.
#[aide_annotate]
async fn patch_event_type(
    State(AppState { ref db, .. }): State<AppState>,
    Path(EventTypeNamePath { event_type_name }): Path<EventTypeNamePath>,
    permissions::Organization { org_id }: permissions::Organization,
    ValidatedJson(data): ValidatedJson<EventTypePatch>,
) -> Result<Json<EventTypeOut>> {
    let evtype = eventtype::Entity::secure_find_by_name(org_id, event_type_name)
        .one(db)
        .await?
        .ok_or_else(|| HttpError::not_found(None, None))?;

    let mut evtype: eventtype::ActiveModel = evtype.into();
    data.update_model(&mut evtype);

    let ret = evtype.update(db).await.map_err(http_error_on_conflict)?;
    Ok(Json(ret.into()))
}

#[derive(Debug, Deserialize, Serialize, Validate, JsonSchema)]
struct DeleteEventTypeQueryParams {
    /// By default event types are archived when "deleted". Passing this to `true` deletes them
    /// entirely.
    #[serde(default)]
    expunge: bool,
}

/// Archive an event type.
///
/// Endpoints already configured to filter on an event type will continue to do so after archival.
/// However, new messages can not be sent with it and endpoints can not filter on it.
/// An event type can be unarchived with the
/// [create operation](#operation/create_event_type_api_v1_event_type__post).
#[aide_annotate(op_id = "v1.event-type.delete")]
async fn delete_event_type(
    State(AppState { ref db, .. }): State<AppState>,
    Path(EventTypeNamePath { event_type_name }): Path<EventTypeNamePath>,
    ValidatedQuery(DeleteEventTypeQueryParams { expunge }): ValidatedQuery<
        DeleteEventTypeQueryParams,
    >,
    permissions::Organization { org_id }: permissions::Organization,
) -> Result<NoContent> {
    let evtype = eventtype::Entity::secure_find_by_name(org_id, event_type_name)
        .one(db)
        .await?
        .ok_or_else(|| HttpError::not_found(None, None))?;

    let mut evtype: eventtype::ActiveModel = evtype.into();

    if expunge {
        evtype.delete(db).await?;
    } else {
        evtype.deleted = Set(true);
        evtype.update(db).await?;
    }
    Ok(NoContent)
}

pub fn router() -> ApiRouter<AppState> {
    let tag = openapi_tag("Event Type");
    ApiRouter::new()
        .api_route_with(
            "/event-type",
            post_with(create_event_type, create_event_type_operation)
                .get_with(list_event_types, list_event_types_operation),
            &tag,
        )
        .api_route_with(
            "/event-type/{event_type_name}",
            get_with(get_event_type, get_event_type_operation)
                .put_with(update_event_type, update_event_type_operation)
                .patch_with(patch_event_type, patch_event_type_operation)
                .delete_with(delete_event_type, delete_event_type_operation),
            &tag,
        )
        .api_route_with(
            "/event-type/export/openapi.json",
            get(api_not_available_in_oss),
            api_not_available_in_oss_docs,
        )
        .api_route_with(
            "/event-type/import/openapi",
            post(api_not_available_in_oss),
            api_not_available_in_oss_docs,
        )
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::ListFetchQueryParams;

    #[test]
    fn test_list_fetch_options_default() {
        let l: ListFetchQueryParams = serde_json::from_value(json!({})).unwrap();
        assert!(!l.include_archived);
        assert!(!l.with_content);
    }
}

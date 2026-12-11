//! Explicit metadata builders for upstream `lib/decorators/api-response.decorator.ts`.
#![allow(non_snake_case, dead_code)]

use serde_json::{Value, json};

use super::helpers::{API_RESPONSE, clean, normalize_type_array, object_from, record};

pub type ApiResponseOptions = Value;
pub type ApiResponseNoStatusOptions = Value;

pub fn ApiResponse(options: ApiResponseOptions) -> Value {
    response_with_status(options, None)
}

pub fn ApiDefaultResponse(options: ApiResponseNoStatusOptions) -> Value {
    response_with_status(options, Some(json!("default")))
}

fn response_with_status(options: Value, status: Option<Value>) -> Value {
    let mut object = object_from(normalize_type_array(options));
    let status_key = status
        .or_else(|| object.remove("status"))
        .unwrap_or_else(|| json!("default"))
        .as_key();
    object
        .entry("description".to_string())
        .or_insert_with(|| json!(""));
    record(
        API_RESPONSE,
        json!({ status_key: clean(Value::Object(object)) }),
    )
}

fn status_response(code: u16, options: Value) -> Value {
    let mut object = object_from(options);
    object.insert("status".to_string(), json!(code));
    ApiResponse(Value::Object(object))
}

trait StatusKey {
    fn as_key(&self) -> String;
}

impl StatusKey for Value {
    fn as_key(&self) -> String {
        match self {
            Value::String(value) => value.clone(),
            Value::Number(value) => value.to_string(),
            other => other.to_string(),
        }
    }
}

pub fn ApiContinueResponse(options: Value) -> Value {
    status_response(100, options)
}
pub fn ApiSwitchingProtocolsResponse(options: Value) -> Value {
    status_response(101, options)
}
pub fn ApiProcessingResponse(options: Value) -> Value {
    status_response(102, options)
}
pub fn ApiEarlyhintsResponse(options: Value) -> Value {
    status_response(103, options)
}
pub fn ApiOkResponse(options: Value) -> Value {
    status_response(200, options)
}
pub fn ApiCreatedResponse(options: Value) -> Value {
    status_response(201, options)
}
pub fn ApiAcceptedResponse(options: Value) -> Value {
    status_response(202, options)
}
pub fn ApiNonAuthoritativeInformationResponse(options: Value) -> Value {
    status_response(203, options)
}
pub fn ApiNoContentResponse(options: Value) -> Value {
    status_response(204, options)
}
pub fn ApiResetContentResponse(options: Value) -> Value {
    status_response(205, options)
}
pub fn ApiPartialContentResponse(options: Value) -> Value {
    status_response(206, options)
}
pub fn ApiAmbiguousResponse(options: Value) -> Value {
    status_response(300, options)
}
pub fn ApiMovedPermanentlyResponse(options: Value) -> Value {
    status_response(301, options)
}
pub fn ApiFoundResponse(options: Value) -> Value {
    status_response(302, options)
}
pub fn ApiSeeOtherResponse(options: Value) -> Value {
    status_response(303, options)
}
pub fn ApiNotModifiedResponse(options: Value) -> Value {
    status_response(304, options)
}
pub fn ApiTemporaryRedirectResponse(options: Value) -> Value {
    status_response(307, options)
}
pub fn ApiPermanentRedirectResponse(options: Value) -> Value {
    status_response(308, options)
}
pub fn ApiBadRequestResponse(options: Value) -> Value {
    status_response(400, options)
}
pub fn ApiUnauthorizedResponse(options: Value) -> Value {
    status_response(401, options)
}
pub fn ApiPaymentRequiredResponse(options: Value) -> Value {
    status_response(402, options)
}
pub fn ApiForbiddenResponse(options: Value) -> Value {
    status_response(403, options)
}
pub fn ApiNotFoundResponse(options: Value) -> Value {
    status_response(404, options)
}
pub fn ApiMethodNotAllowedResponse(options: Value) -> Value {
    status_response(405, options)
}
pub fn ApiNotAcceptableResponse(options: Value) -> Value {
    status_response(406, options)
}
pub fn ApiProxyAuthenticationRequiredResponse(options: Value) -> Value {
    status_response(407, options)
}
pub fn ApiRequestTimeoutResponse(options: Value) -> Value {
    status_response(408, options)
}
pub fn ApiConflictResponse(options: Value) -> Value {
    status_response(409, options)
}
pub fn ApiGoneResponse(options: Value) -> Value {
    status_response(410, options)
}
pub fn ApiLengthRequiredResponse(options: Value) -> Value {
    status_response(411, options)
}
pub fn ApiPreconditionFailedResponse(options: Value) -> Value {
    status_response(412, options)
}
pub fn ApiPayloadTooLargeResponse(options: Value) -> Value {
    status_response(413, options)
}
pub fn ApiUriTooLongResponse(options: Value) -> Value {
    status_response(414, options)
}
pub fn ApiUnsupportedMediaTypeResponse(options: Value) -> Value {
    status_response(415, options)
}
pub fn ApiRequestedRangeNotSatisfiableResponse(options: Value) -> Value {
    status_response(416, options)
}
pub fn ApiExpectationFailedResponse(options: Value) -> Value {
    status_response(417, options)
}
pub fn ApiIAmATeapotResponse(options: Value) -> Value {
    status_response(418, options)
}
pub fn ApiMisdirectedResponse(options: Value) -> Value {
    status_response(421, options)
}
pub fn ApiUnprocessableEntityResponse(options: Value) -> Value {
    status_response(422, options)
}
pub fn ApiFailedDependencyResponse(options: Value) -> Value {
    status_response(424, options)
}
pub fn ApiPreconditionRequiredResponse(options: Value) -> Value {
    status_response(428, options)
}
pub fn ApiTooManyRequestsResponse(options: Value) -> Value {
    status_response(429, options)
}
pub fn ApiInternalServerErrorResponse(options: Value) -> Value {
    status_response(500, options)
}
pub fn ApiNotImplementedResponse(options: Value) -> Value {
    status_response(501, options)
}
pub fn ApiBadGatewayResponse(options: Value) -> Value {
    status_response(502, options)
}
pub fn ApiServiceUnavailableResponse(options: Value) -> Value {
    status_response(503, options)
}
pub fn ApiGatewayTimeoutResponse(options: Value) -> Value {
    status_response(504, options)
}
pub fn ApiHttpVersionNotSupportedResponse(options: Value) -> Value {
    status_response(505, options)
}

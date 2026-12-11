use nest_swagger::openapi::plugin::utils::isFilenameMatched;
use nest_swagger::openapi::plugin::{
    METADATA_FACTORY_NAME, OPENAPI_NAMESPACE, OPENAPI_PACKAGE_NAME, mergePluginOptions,
    pluginDebugLogger,
};
use serde_json::json;

#[test]
fn plugin_constants_match_upstream_values() {
    assert_eq!(OPENAPI_NAMESPACE(), "openapi");
    assert_eq!(OPENAPI_PACKAGE_NAME(), "@nestjs/swagger");
    assert_eq!(METADATA_FACTORY_NAME(), "_OPENAPI_METADATA_FACTORY");
}

#[test]
fn merge_plugin_options_applies_defaults_and_normalizes_suffixes() {
    let options = mergePluginOptions(Some(json!({
        "dtoFileNameSuffix": ".model.ts",
        "controllerFileNameSuffix": [".ts", ".resource.ts"],
        "readonly": true
    })));

    assert_eq!(options["dtoFileNameSuffix"], json!([".model.ts"]));
    assert_eq!(options["controllerFileNameSuffix"], json!([".resource.ts"]));
    assert_eq!(options["classValidatorShim"], true);
    assert_eq!(options["readonly"], true);
}

#[test]
fn filename_matching_and_debug_logger_have_real_behavior() {
    assert!(isFilenameMatched(&[".dto.ts", ".entity.ts"], "user.dto.ts"));
    assert!(!isFilenameMatched(&[".controller.ts"], "user.service.ts"));

    let mut logger = pluginDebugLogger();
    logger.warn("careful");
    assert_eq!(logger.warnings, vec!["careful"]);
}

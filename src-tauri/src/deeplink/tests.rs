use super::mcp::parse_mcp_apps;
use super::parse_deeplink_url;
use super::provider::parse_and_merge_config;
use super::utils::decode_base64_param;
use base64::Engine as _;

#[test]
fn parses_pi_provider_link() {
    let request = parse_deeplink_url(
        "piswitch://v1/import?resource=provider&app=pi&name=Demo&endpoint=https%3A%2F%2Fexample.com%2Fv1&apiKey=secret&model=gpt-demo",
    )
    .expect("parse Pi provider link");
    assert_eq!(request.resource, "provider");
    assert_eq!(request.app.as_deref(), Some("pi"));
    assert_eq!(request.name.as_deref(), Some("Demo"));
    assert_eq!(request.endpoint.as_deref(), Some("https://example.com/v1"));
}

#[test]
fn parses_omp_provider_link() {
    let request = parse_deeplink_url(
        "piswitch://v1/import?resource=provider&app=omp&name=OMP&endpoint=https%3A%2F%2Fexample.com&model=model-1",
    )
    .expect("parse OMP provider link");
    assert_eq!(request.app.as_deref(), Some("omp"));
}

#[test]
fn rejects_removed_app_provider_link() {
    let error = parse_deeplink_url(
        "piswitch://v1/import?resource=provider&app=claude&name=Legacy&endpoint=https%3A%2F%2Fexample.com",
    )
    .expect_err("Claude must not be accepted");
    assert!(error.to_string().contains("pi") && error.to_string().contains("omp"));
}

#[test]
fn mcp_links_accept_only_omp() {
    let request = parse_deeplink_url("piswitch://v1/import?resource=mcp&apps=omp&config=e30%3D")
        .expect("parse OMP MCP link");
    assert_eq!(request.apps.as_deref(), Some("omp"));
    assert!(parse_mcp_apps("omp").expect("parse apps").omp);
    assert!(parse_mcp_apps("pi").is_err());
    assert!(parse_mcp_apps("claude").is_err());
}

#[test]
fn parses_pi_prompt_link() {
    let content = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode("# Prompt\nHello");
    let request = parse_deeplink_url(&format!(
        "piswitch://v1/import?resource=prompt&app=pi&name=Greeting&content={content}"
    ))
    .expect("parse prompt link");
    assert_eq!(request.app.as_deref(), Some("pi"));
    assert_eq!(
        decode_base64_param("content", request.content.as_deref().unwrap()).unwrap(),
        b"# Prompt\nHello"
    );
}

#[test]
fn merges_embedded_pi_provider_json() {
    let config = serde_json::json!({
        "baseUrl": "https://api.example.com/v1",
        "apiKey": "secret",
        "api": "openai-completions",
        "models": [{ "id": "model-1", "name": "Model 1" }]
    });
    let encoded = base64::engine::general_purpose::URL_SAFE_NO_PAD
        .encode(serde_json::to_vec(&config).unwrap());
    let request = super::DeepLinkImportRequest {
        version: "v1".into(),
        resource: "provider".into(),
        app: Some("pi".into()),
        name: Some("Embedded".into()),
        config: Some(encoded),
        config_format: Some("json".into()),
        ..Default::default()
    };
    let merged = parse_and_merge_config(&request).expect("merge config");
    assert_eq!(
        merged.endpoint.as_deref(),
        Some("https://api.example.com/v1")
    );
    assert_eq!(merged.api_key.as_deref(), Some("secret"));
    assert_eq!(merged.model.as_deref(), Some("model-1"));
}

#[test]
fn rejects_wrong_scheme_and_version() {
    assert!(parse_deeplink_url("ccswitch://v1/import?resource=provider&app=pi&name=X").is_err());
    assert!(parse_deeplink_url("piswitch://v2/import?resource=provider&app=pi&name=X").is_err());
}

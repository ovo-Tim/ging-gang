use backend::conf::EmbeddingModelConfig;
use backend::embedding::EmbeddingModel;
use httpmock::MockServer;
use serde_json::json;

#[tokio::test]
async fn get_embedding_returns_parsed_vector() {
    // Start a mock HTTP server
    let server = MockServer::start_async().await;

    // Mock the embedding API endpoint to return a known 2D vector
    let _mock = server.mock(|when, then| {
        when.method("POST").path("/");
        then.status(200)
            .header("content-type", "application/json")
            .json_body(json!([[1.0_f32, 2.0_f32, 3.5_f32]]));
    });

    // Configure the EmbeddingModel to call the mock server
    let conf = EmbeddingModelConfig {
        api_url: server.url("/"),
        api_key: None,
        model: None,
    };

    let model = EmbeddingModel::new(conf);

    // Call the method under test
    let embedding = model
        .get_embedding("hello world")
        .await
        .expect("expected embedding to be returned");

    // Verify that we received exactly the vector from the mocked response
    assert_eq!(embedding, vec![1.0_f32, 2.0_f32, 3.5_f32]);
}



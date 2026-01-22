use backend::conf::Config;
use backend::get_user_description::persist_description_and_embeddings;
use std::time::{SystemTime, UNIX_EPOCH};
use tokio_postgres::NoTls;
use tracing::info;

mod common;

use common::{setup_test_app, signup};

#[tokio::test]
async fn test_persist_description_and_embeddings() {
    let (app, state) = setup_test_app().await;

    // Generate unique email
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let email = format!("desc_test_{}@chat.com", ts);

    // Create a user using the signup helper
    let user_id = signup(&app, &email, &format!("DescUser_{}", ts)).await;

    // Create a properly formatted description response
    let description_response = r#"
[Overall]
I am a software engineer who loves building applications and solving complex problems. I enjoy working with modern technologies and contributing to open source projects.

[Personality]
I am analytical, detail-oriented, and enjoy collaborative work. I value clear communication and continuous learning.

[Hobbies]
I enjoy reading technical books, playing chess, and hiking on weekends. I also like experimenting with new programming languages.

[Professional Interests]
I am interested in distributed systems, machine learning, and cloud computing. I follow the latest trends in software architecture.
<interaction_ends/>
"#;

    // Call persist_description_and_embeddings
    // This uses the actual embedding API from the config
    let result: Result<(), Box<dyn std::error::Error>> =
        persist_description_and_embeddings(user_id, description_response, &state).await;

    // Log the result for debugging
    if let Err(e) = &result {
        info!("persist_description_and_embeddings failed: {}", e);
    }

    // Query the database directly using a new connection to the same database
    let conf = Config::new().expect("Failed to load config");
    let (client, conn) = tokio_postgres::connect(&conf.db_config.conn_conf, NoTls)
        .await
        .expect("Failed to connect to database");

    tokio::spawn(async move {
        if let Err(e) = conn.await {
            eprintln!("connection error: {}", e);
        }
    });

    // First verify descriptions were saved (this should always succeed if parsing worked)
    let desc_row = client
        .query_opt(
            "SELECT main_description, personality, hobbies, profession_interests FROM user_generated_description WHERE user_id = $1",
            &[&user_id],
        )
        .await
        .expect("Failed to query user description");

    let desc_row = desc_row.expect("Description should always be saved to database");
    let main_desc: String = desc_row.get("main_description");
    let personality: String = desc_row.get("personality");
    let hobbies: String = desc_row.get("hobbies");
    let profession: String = desc_row.get("profession_interests");

    // Verify the descriptions were parsed and saved correctly
    assert!(
        main_desc.contains("software engineer"),
        "Main description should contain parsed content"
    );
    assert!(
        personality.contains("analytical"),
        "Personality should contain parsed content"
    );
    assert!(
        hobbies.contains("reading technical books"),
        "Hobbies should contain parsed content"
    );
    assert!(
        profession.contains("distributed systems"),
        "Profession interests should contain parsed content"
    );

    // Now verify the result - if it failed, we need to know why
    match result {
        Ok(_) => {
            // Function succeeded - verify vectors were actually saved
            let vector_row = client
                .query_opt(
                    "SELECT main_vector FROM user_main_vector WHERE user_id = $1",
                    &[&user_id],
                )
                .await
                .expect("Failed to query main vector");

            assert!(
                vector_row.is_some(),
                "Main vector MUST be saved when persist succeeds. Check embedding API configuration."
            );

            let other_vector_row = client
                .query_opt(
                    "SELECT personality_vector, hobbies_vector, profession_interests_vector FROM user_other_vector WHERE user_id = $1",
                    &[&user_id],
                )
                .await
                .expect("Failed to query other vectors");

            assert!(
                other_vector_row.is_some(),
                "Other vectors MUST be saved when persist succeeds. Check embedding API configuration."
            );

            // Verify vector dimensions
            if let Some(row) = vector_row {
                use pgvector::Vector;
                let main_vec: Vector = row.get("main_vector");
                assert_eq!(
                    main_vec.to_vec().len(),
                    1024,
                    "Main vector should have dimension 1024, got {}",
                    main_vec.to_vec().len()
                );
            }
        }
        Err(e) => {
            // Function failed - check if vectors were saved anyway (they shouldn't be)
            let vector_row = client
                .query_opt(
                    "SELECT main_vector FROM user_main_vector WHERE user_id = $1",
                    &[&user_id],
                )
                .await
                .expect("Failed to query main vector");

            if vector_row.is_some() {
                panic!(
                    "Vectors were saved even though persist_description_and_embeddings returned error: {}",
                    e
                );
            }

            // The error should be about embeddings or database operations
            let error_msg = e.to_string();
            info!("Expected error occurred: {}", error_msg);

            // Fail the test with a clear message about what went wrong
            panic!(
                "persist_description_and_embeddings failed: {}. \
                This likely means the embedding API is not available or misconfigured. \
                Check your embedding_model_config in conf.toml. \
                Error: {}",
                error_msg, e
            );
        }
    }
}

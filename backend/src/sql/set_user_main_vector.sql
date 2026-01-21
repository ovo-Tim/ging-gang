INSERT INTO user_main_vector (
    user_id,
    main_vector
)
VALUES ($1, $2)
ON CONFLICT (user_id) DO UPDATE SET
    main_vector = EXCLUDED.main_vector;


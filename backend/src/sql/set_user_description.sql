INSERT INTO user_generated_description (
    user_id,
    main_description,
    personality,
    hobbies,
    profession_interests
)
VALUES ($1, $2, $3, $4, $5)
ON CONFLICT (user_id) DO UPDATE SET
    main_description = EXCLUDED.main_description,
    personality = EXCLUDED.personality,
    hobbies = EXCLUDED.hobbies,
    profession_interests = EXCLUDED.profession_interests;


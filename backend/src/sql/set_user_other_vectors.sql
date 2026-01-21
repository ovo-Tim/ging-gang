INSERT INTO user_other_vector (
    user_id,
    personality_vector,
    hobbies_vector,
    profession_interests_vector
)
VALUES (
    $1,
    $2,
    $3,
    $4
)
ON CONFLICT (user_id) DO UPDATE SET
    personality_vector = EXCLUDED.personality_vector,
    hobbies_vector = EXCLUDED.hobbies_vector,
    profession_interests_vector = EXCLUDED.profession_interests_vector;


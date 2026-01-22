INSERT INTO user_avatar_data (user_id, avatar_data, mime_type)
VALUES ($1, $2, $3)
ON CONFLICT (user_id) 
DO UPDATE SET 
    avatar_data = EXCLUDED.avatar_data,
    mime_type = EXCLUDED.mime_type

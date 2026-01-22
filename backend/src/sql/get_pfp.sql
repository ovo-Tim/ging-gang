SELECT avatar_data, mime_type
FROM user_avatar_data
WHERE user_id = $1

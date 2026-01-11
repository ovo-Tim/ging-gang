WITH inserted_message AS (
    INSERT INTO private_chat_messages (sender_id, receiver_id, content, message_type)
    VALUES ($1, $2, '[Image]', 'image')
    RETURNING message_id
)
INSERT INTO chat_message_images (message_id, image_data, mime_type)
SELECT message_id, $3, $4
FROM inserted_message
RETURNING message_id;
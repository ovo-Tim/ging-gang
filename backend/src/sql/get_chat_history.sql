SELECT message_id, sender_id, receiver_id, content, message_type, created_at, is_read
FROM private_chat_messages
WHERE (sender_id = $1 AND receiver_id = $2)
    OR (sender_id = $2 AND receiver_id = $1)
ORDER BY created_at DESC
LIMIT $3 OFFSET $4
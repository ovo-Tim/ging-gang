SELECT message_id, sender_id, receiver_id, content, message_type, created_at, is_read
FROM private_chat_messages
WHERE 
    ((sender_id = $1 AND receiver_id = $2) OR (sender_id = $2 AND receiver_id = $1))
    AND message_id < $3
ORDER BY message_id DESC
LIMIT $4
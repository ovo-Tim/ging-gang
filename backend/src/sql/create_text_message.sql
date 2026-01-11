INSERT INTO private_chat_messages (sender_id, receiver_id, content, message_type)
VALUES ($1, $2, $3, 'text')
RETURNING message_id
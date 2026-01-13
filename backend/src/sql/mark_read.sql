UPDATE private_chat_messages
SET is_read = TRUE
WHERE receiver_id = $1 AND sender_id = $2 AND is_read = FALSE
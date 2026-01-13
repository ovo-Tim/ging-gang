SELECT sender_id, COUNT(*) as unread_count
FROM private_chat_messages
WHERE receiver_id = $1 AND is_read = FALSE
GROUP BY sender_id
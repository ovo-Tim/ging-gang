SELECT i.image_data, i.mime_type
FROM chat_message_images i
JOIN private_chat_messages m ON i.message_id = m.message_id
WHERE i.message_id = $1
    AND (m.sender_id = $2 OR m.receiver_id = $2)
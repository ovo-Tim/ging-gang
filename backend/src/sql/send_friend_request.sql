INSERT INTO user_friends (user_a_id, user_b_id, status, requester_id)
VALUES ($1, $2, 'Pending', $3)

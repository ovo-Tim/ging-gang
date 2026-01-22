INSERT INTO user_friends (user_a_id, user_b_id, status, requester_id)
VALUES ($1, $2, 'Blocked', $3)
ON CONFLICT (user_a_id, user_b_id)
DO UPDATE SET status = 'Blocked', requester_id = $3

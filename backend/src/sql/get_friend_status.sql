SELECT status FROM user_friends
WHERE user_a_id = $1 AND user_b_id = $2

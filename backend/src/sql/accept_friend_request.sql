UPDATE user_friends
SET status = 'Friends'
WHERE user_a_id = $1 AND user_b_id = $2 AND status = 'Pending'

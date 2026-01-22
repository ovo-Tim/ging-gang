-- Unblock a user by removing the blocked status
DELETE FROM user_friends
WHERE (user_a_id = $1 AND user_b_id = $2)
   OR (user_a_id = $2 AND user_b_id = $1)
AND status = 'Blocked'
AND requester_id = $3

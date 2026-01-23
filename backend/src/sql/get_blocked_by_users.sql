-- Get users that have blocked the current user
SELECT 
    CASE 
        WHEN user_a_id = $1 THEN user_b_id
        ELSE user_a_id
    END AS user_id,
    ub.nickname,
    ul.email,
    ub.description
FROM user_friends uf
LEFT JOIN user_base ub ON (
    CASE 
        WHEN user_a_id = $1 THEN user_b_id
        ELSE user_a_id
    END = ub.user_id
)
LEFT JOIN user_login ul ON ub.user_id = ul.user_id
WHERE (user_a_id = $1 OR user_b_id = $1)
AND status = 'Blocked'
AND requester_id != $1

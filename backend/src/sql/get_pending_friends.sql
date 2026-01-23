SELECT
    ub.user_id,
    ub.nickname,
    ul.email,
    ub.description,
    uf.requester_id,
    CASE 
        WHEN uf.requester_id = $1 THEN true
        ELSE false
    END as is_sent_by_me
FROM user_friends uf
JOIN user_base ub ON (
    (uf.user_a_id = $1 AND ub.user_id = uf.user_b_id) OR
    (uf.user_b_id = $1 AND ub.user_id = uf.user_a_id)
)
JOIN user_login ul ON ub.user_id = ul.user_id
WHERE (uf.user_a_id = $1 OR uf.user_b_id = $1)
AND uf.status = 'Pending'
AND uf.requester_id != $1

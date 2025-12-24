SELECT b.user_id, b.nickname, l.email
FROM user_base b
JOIN user_login l ON b.user_id = l.user_id
WHERE b.user_id = $1
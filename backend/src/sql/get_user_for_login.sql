SELECT b.user_id, b.nickname, l.email, l.password_hash, b.description
FROM user_base b
JOIN user_login l ON b.user_id = l.user_id
WHERE l.email = $1
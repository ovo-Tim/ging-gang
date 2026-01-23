WITH me AS (
    SELECT
        m.main_vector,
        o.personality_vector,
        o.hobbies_vector,
        o.profession_interests_vector
    FROM user_main_vector m
    JOIN user_other_vector o ON o.user_id = m.user_id
    WHERE m.user_id = $1
      AND m.main_vector IS NOT NULL
      AND o.personality_vector IS NOT NULL
      AND o.hobbies_vector IS NOT NULL
      AND o.profession_interests_vector IS NOT NULL
)
SELECT
    ub.user_id,
    ub.nickname,
    ub.description,
    (
        ($2::real) * (um.main_vector <-> me.main_vector) +
        ($3::real) * (uo.personality_vector <-> me.personality_vector) +
        ($4::real) * (uo.hobbies_vector <-> me.hobbies_vector) +
        ($5::real) * (uo.profession_interests_vector <-> me.profession_interests_vector)
    ) AS distance
FROM user_base ub
JOIN user_main_vector um ON um.user_id = ub.user_id
JOIN user_other_vector uo ON uo.user_id = ub.user_id
CROSS JOIN me
WHERE ub.user_id <> $1
  AND um.main_vector IS NOT NULL
  AND uo.personality_vector IS NOT NULL
  AND uo.hobbies_vector IS NOT NULL
  AND uo.profession_interests_vector IS NOT NULL
  AND (
        ($2::real) * (um.main_vector <-> me.main_vector) +
        ($3::real) * (uo.personality_vector <-> me.personality_vector) +
        ($4::real) * (uo.hobbies_vector <-> me.hobbies_vector) +
        ($5::real) * (uo.profession_interests_vector <-> me.profession_interests_vector)
      ) IS NOT NULL
  AND NOT EXISTS (
    SELECT 1 FROM user_friends uf
    WHERE ((uf.user_a_id = $1 AND uf.user_b_id = ub.user_id) OR
           (uf.user_b_id = $1 AND uf.user_a_id = ub.user_id))
    AND uf.status IN ('Friends', 'Pending', 'Blocked')
  )
ORDER BY distance ASC
LIMIT $6;


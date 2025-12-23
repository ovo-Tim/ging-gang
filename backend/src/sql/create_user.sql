WITH inserted_user AS (
    -- Step 1: Insert into user_base and return the generated user_id
    INSERT INTO user_base (
        nickname,
        description,
        birth_date,
        gender
    )
    VALUES (
        $1,   -- nickname
        NULL, -- description
        NULL, -- birth_date
        NULL  -- gender
    )
    RETURNING user_id
)
-- Step 2: Use the user_id returned from the previous step to insert into user_login
INSERT INTO user_login (
    user_id,
    email,
    password_hash
)
SELECT
    user_id, -- Get user_id from the CTE (inserted_user)
    $2, -- email
    $3  -- password_hash
FROM
    inserted_user
RETURNING user_id; -- Optional: return the newly inserted user_id for confirmation
-- YOU SHOULD CREATE THE DATABASE AND USER ggg FIRST.
-- example: CREATE USER ggg WITH PASSWORD 'pass';
-- And you need to create the database and enable the vector extension AS SUPERUSER.
-- example:
-- CREATE DATABASE ggg_db WITH OWNER = ggg;
-- CREATE EXTENSION IF NOT EXISTS vector;


CREATE TABLE user_base (
    user_id SERIAL PRIMARY KEY,
    nickname TEXT NOT NULL,
    description TEXT,
    birth_date DATE,
    gender TEXT,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

-- Data that only will be used in the login process.
CREATE TABLE user_login (
    user_id INTEGER PRIMARY KEY REFERENCES user_base(user_id) ON DELETE CASCADE,

    email TEXT NOT NULL UNIQUE,
    password_hash TEXT NOT NULL
);

CREATE TABLE user_friends (
    user_a_id INTEGER NOT NULL REFERENCES user_base(user_id) ON DELETE CASCADE,
    user_b_id INTEGER NOT NULL REFERENCES user_base(user_id) ON DELETE CASCADE,
    status TEXT NOT NULL CHECK (status IN ('Friends', 'Pending', 'Blocked')),
    PRIMARY KEY (user_a_id, user_b_id),
    -- Make sure (user_a_id < user_b_id) to avoid duplicate entries
    CONSTRAINT ordered_pair CHECK (user_a_id < user_b_id)
);

-- LLM generated descriptions.
CREATE TABLE user_generated_description (
    user_id INTEGER PRIMARY KEY REFERENCES user_base(user_id) ON DELETE CASCADE,

    main_description TEXT,
    personality TEXT,
    hobbies TEXT,
    profession_interests TEXT
);

CREATE TABLE user_main_vector (
    user_id INTEGER PRIMARY KEY REFERENCES user_base(user_id) ON DELETE CASCADE,

    main_vector vector(1024)
);

CREATE TABLE user_other_vector (
    user_id INTEGER PRIMARY KEY REFERENCES user_base(user_id) ON DELETE CASCADE,

    personality_vector vector(1024),
    hobbies_vector vector(1024),
    profession_interests_vector vector(1024)
);

-- Avatar is annoying. We will store it in another table for now, and maybe we
-- will use a CDN in the future.
CREATE TABLE user_avatar_data (
    user_id INTEGER PRIMARY KEY REFERENCES user_base(user_id) ON DELETE CASCADE,

    avatar_data BYTEA,
    mime_type TEXT,
    -- We don't read this for now.
    cdn_url TEXT,

    CONSTRAINT chk_avatar_data_mime_type
        CHECK ( (avatar_data IS NULL) OR (mime_type IS NOT NULL) )
);

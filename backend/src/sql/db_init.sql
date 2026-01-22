-- YOU SHOULD CREATE THE DATABASE AND USER ggg FIRST.
-- example: CREATE USER ggg WITH PASSWORD 'pass';
-- And you need to create the database and enable the vector extension AS SUPERUSER.
-- example:
-- CREATE DATABASE ggg_db WITH OWNER = ggg;
-- CREATE EXTENSION IF NOT EXISTS vector;


CREATE TABLE IF NOT EXISTS user_base (
    user_id SERIAL PRIMARY KEY,
    nickname TEXT NOT NULL,
    description TEXT,
    birth_date DATE,
    gender TEXT,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

-- Data that only will be used in the login process.
CREATE TABLE IF NOT EXISTS user_login (
    user_id INTEGER PRIMARY KEY REFERENCES user_base(user_id) ON DELETE CASCADE,

    email TEXT NOT NULL UNIQUE,
    password_hash TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS user_friends (
    user_a_id INTEGER NOT NULL REFERENCES user_base(user_id) ON DELETE CASCADE,
    user_b_id INTEGER NOT NULL REFERENCES user_base(user_id) ON DELETE CASCADE,
    status TEXT NOT NULL CHECK (status IN ('Friends', 'Pending', 'Blocked')),
    requester_id INTEGER REFERENCES user_base(user_id) ON DELETE CASCADE,
    PRIMARY KEY (user_a_id, user_b_id),
    -- Make sure (user_a_id < user_b_id) to avoid duplicate entries
    CONSTRAINT ordered_pair CHECK (user_a_id < user_b_id)
);

-- LLM generated descriptions.
CREATE TABLE IF NOT EXISTS user_generated_description (
    user_id INTEGER PRIMARY KEY REFERENCES user_base(user_id) ON DELETE CASCADE,

    main_description TEXT,
    personality TEXT,
    hobbies TEXT,
    profession_interests TEXT
);

CREATE TABLE IF NOT EXISTS user_main_vector (
    user_id INTEGER PRIMARY KEY REFERENCES user_base(user_id) ON DELETE CASCADE,

    main_vector vector(1024)
);

CREATE TABLE IF NOT EXISTS user_other_vector (
    user_id INTEGER PRIMARY KEY REFERENCES user_base(user_id) ON DELETE CASCADE,

    personality_vector vector(1024),
    hobbies_vector vector(1024),
    profession_interests_vector vector(1024)
);

-- Avatar is annoying. We will store it in another table for now, and maybe we
-- will use a CDN in the future.
CREATE TABLE IF NOT EXISTS user_avatar_data (
    user_id INTEGER PRIMARY KEY REFERENCES user_base(user_id) ON DELETE CASCADE,

    avatar_data BYTEA,
    mime_type TEXT,
    -- We don't read this for now.
    cdn_url TEXT,

    CONSTRAINT chk_avatar_data_mime_type
        CHECK ( (avatar_data IS NULL) OR (mime_type IS NOT NULL) )
);

CREATE TABLE IF NOT EXISTS private_chat_messages (
    message_id BIGSERIAL PRIMARY KEY,

    sender_id INTEGER NOT NULL REFERENCES user_base(user_id) ON DELETE CASCADE,
    receiver_id INTEGER NOT NULL REFERENCES user_base(user_id) ON DELETE CASCADE,

    content TEXT NOT NULL,

    message_type TEXT DEFAULT 'text',

    is_read BOOLEAN DEFAULT FALSE,

    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,

    CONSTRAINT chk_sender_receiver_diff CHECK (sender_id <> receiver_id)
);

-- Create indexes to improve query performance.

-- Scenario 1: Retrieve chat history between two users (ordered by time).
-- This typically involves querying: (sender=A AND receiver=B) OR (sender=B AND receiver=A).
CREATE INDEX IF NOT EXISTS idx_chat_sender_receiver ON private_chat_messages (sender_id, receiver_id);
CREATE INDEX IF NOT EXISTS idx_chat_receiver_sender ON private_chat_messages (receiver_id, sender_id);

-- Scenario 2: Retrieve the list of unread messages for a specific user.
CREATE INDEX IF NOT EXISTS idx_chat_unread ON private_chat_messages (receiver_id) WHERE is_read = FALSE;

-- Scenario 3: Pagination and sorting based on timestamp.
CREATE INDEX IF NOT EXISTS idx_chat_timestamp ON private_chat_messages (created_at);



CREATE TABLE IF NOT EXISTS chat_message_images (
    message_id BIGINT PRIMARY KEY REFERENCES private_chat_messages(message_id) ON DELETE CASCADE,

    image_data BYTEA NOT NULL,
    mime_type TEXT NOT NULL,
    file_name TEXT,
    file_size INTEGER,

    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);
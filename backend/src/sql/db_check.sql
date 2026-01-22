-- Database Integrity Validation Script
-- Returns: Boolean (true = Structure is valid, false = Structure is missing or incorrect)

WITH checklist AS (
    ----------------------------------------------------------------
    -- 1. Check Extensions
    ----------------------------------------------------------------
    SELECT
        'Extension: vector' AS check_item,
        EXISTS(SELECT 1 FROM pg_extension WHERE extname = 'vector') AS passed

    UNION ALL

    ----------------------------------------------------------------
    -- 2. Check all required tables exist
    ----------------------------------------------------------------
    SELECT
        'Tables Exist',
        (SELECT COUNT(*) FROM information_schema.tables
         WHERE table_schema = 'public'
         AND table_name IN (
             'user_base',
             'user_login',
             'user_friends',
             'user_generated_description',
             'user_main_vector',
             'user_other_vector',
             'user_avatar_data',
             'private_chat_messages',
             'chat_message_images'
         )) = 9

    UNION ALL

    ----------------------------------------------------------------
    -- 3. Check key columns and their properties (e.g., NOT NULL, Type)
    ----------------------------------------------------------------
    -- Check user_base.nickname (Must exist and be NOT NULL)
    SELECT 'Col: user_base.nickname NOT NULL', EXISTS(
        SELECT 1 FROM information_schema.columns
        WHERE table_name = 'user_base' AND column_name = 'nickname' AND is_nullable = 'NO'
    )
    UNION ALL
    -- Check user_login.email (Must exist and be NOT NULL)
    SELECT 'Col: user_login.email NOT NULL', EXISTS(
        SELECT 1 FROM information_schema.columns
        WHERE table_name = 'user_login' AND column_name = 'email' AND is_nullable = 'NO'
    )
    UNION ALL
    -- Check user_main_vector.main_vector (Must be 'vector' type)
    SELECT 'Col: user_main_vector type is vector', EXISTS(
        SELECT 1 FROM information_schema.columns
        WHERE table_name = 'user_main_vector'
        AND column_name = 'main_vector'
        AND udt_name = 'vector'
    )
    UNION ALL
    -- Check user_other_vector columns (Checking one vector column as a sample)
    SELECT 'Col: user_other_vector type is vector', EXISTS(
        SELECT 1 FROM information_schema.columns
        WHERE table_name = 'user_other_vector'
        AND column_name = 'personality_vector'
        AND udt_name = 'vector'
    )
    UNION ALL
    -- Check private_chat_messages.content
    SELECT 'Col: private_chat_messages.content NOT NULL', EXISTS(
        SELECT 1 FROM information_schema.columns
        WHERE table_name = 'private_chat_messages' AND column_name = 'content' AND is_nullable = 'NO'
    )
    UNION ALL
    -- Check chat_message_images.image_data (Must be bytea and NOT NULL)
    SELECT 'Col: chat_message_images.image_data BYTEA NOT NULL', EXISTS(
        SELECT 1 FROM information_schema.columns
        WHERE table_name = 'chat_message_images'
        AND column_name = 'image_data'
        AND is_nullable = 'NO'
        AND udt_name = 'bytea'
    )
    UNION ALL
    -- Check chat_message_images.mime_type
    SELECT 'Col: chat_message_images.mime_type NOT NULL', EXISTS(
        SELECT 1 FROM information_schema.columns
        WHERE table_name = 'chat_message_images'
        AND column_name = 'mime_type'
        AND is_nullable = 'NO'
    )

    UNION ALL

    ----------------------------------------------------------------
    -- 4. Check explicitly named constraints
    ----------------------------------------------------------------
    -- Check user_friends.requester_id column
    SELECT 'Col: user_friends.requester_id', EXISTS(
        SELECT 1 FROM information_schema.columns
        WHERE table_name = 'user_friends' AND column_name = 'requester_id'
    )
    UNION ALL
    -- Check 'ordered_pair' constraint in user_friends (Ensures user_a_id < user_b_id)
    SELECT 'Constraint: ordered_pair exists', EXISTS(
        SELECT 1 FROM information_schema.table_constraints
        WHERE table_name = 'user_friends'
        AND constraint_name = 'ordered_pair'
        AND constraint_type = 'CHECK'
    )
    UNION ALL
    -- Check 'chk_avatar_data_mime_type' constraint in user_avatar_data
    SELECT 'Constraint: chk_avatar_data_mime_type exists', EXISTS(
        SELECT 1 FROM information_schema.table_constraints
        WHERE table_name = 'user_avatar_data'
        AND constraint_name = 'chk_avatar_data_mime_type'
        AND constraint_type = 'CHECK'
    )
    UNION ALL
     -- Check 'chk_sender_receiver_diff' in private_chat_messages
    SELECT 'Constraint: chk_sender_receiver_diff exists', EXISTS(
        SELECT 1 FROM information_schema.table_constraints
        WHERE table_name = 'private_chat_messages'
        AND constraint_name = 'chk_sender_receiver_diff'
        AND constraint_type = 'CHECK'
    )

    UNION ALL
    ----------------------------------------------------------------
    -- 5. Check Indexes (Crucial for Chat Performance)
    ----------------------------------------------------------------
    -- Check main chat index
    SELECT 'Index: idx_chat_sender_receiver exists', EXISTS(
        SELECT 1 FROM pg_indexes
        WHERE tablename = 'private_chat_messages' AND indexname = 'idx_chat_sender_receiver'
    )
    UNION ALL
    -- Check unread index
    SELECT 'Index: idx_chat_unread exists', EXISTS(
        SELECT 1 FROM pg_indexes
        WHERE tablename = 'private_chat_messages' AND indexname = 'idx_chat_unread'
    )
)
-- Aggregate results: If any check failed (false), the final result is false
SELECT bool_and(passed) AS is_database_valid FROM checklist;
ALTER TABLE cf_archive ADD COLUMN user_id INTEGER NOT NULL REFERENCES users(id);
ALTER TABLE cf_archive ADD COLUMN grouped BOOLEAN NOT NULL;

DROP INDEX cf_archive_game_number_idx;
DROP INDEX cf_archive_message_id_unique_idx;
DROP INDEX cf_archive_users_user_id_idx;

CREATE UNIQUE INDEX cf_archive_user_id_game_number_message_id_unique_idx ON cf_archive(user_id, game_number, message_id);

DROP TABLE cf_archive_users;

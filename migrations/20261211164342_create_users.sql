-- Add migration script here
CREATE TABLE users (
    id       bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    username text NOT NULL,
    email    text NOT NULL,
    password text NOT NULL
);

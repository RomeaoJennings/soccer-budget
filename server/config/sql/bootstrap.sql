CREATE TABLE IF NOT EXISTS players (
    id INTEGER PRIMARY KEY,
    first_name TEXT NOT NULL,
    last_name TEXT NOT NULL,
    number INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS parents (
    id INTEGER PRIMARY KEY,
    first_name TEXT NOT NULL,
    last_name TEXT NOT NULL,
    phone TEXT NOT NULL,
    email TEXT NOT NULL,
    password_hash TEXT NOT NULL DEFAULT ''
);

CREATE TABLE IF NOT EXISTS parents_players (
    parent_id NOT NULL,
    player_id NOT NULL,
    PRIMARY KEY (parent_id, player_id),
    FOREIGN KEY (parent_id) REFERENCES parents(id),
    FOREIGN KEY (player_id) REFERENCES players(id)
);


INSERT INTO players (first_name, last_name, number) VALUES 
    ('Marta', 'Vieira da Silva', 10),
    ('Alex', 'Morgan', 13),
    ('Sam', 'Kerr', 20),
    ('Ada', 'Hegerberg', 14),
    ('Wendie', 'Renard', 3),
    ('Lucy', 'Bronze', 2),
    ('Aitana', 'Bonmatí', 14),
    ('Rose', 'Lavelle', 16),
    ('Alexandra', 'Popp', 11),
    ('Christine', 'Sinclair', 12);

INSERT INTO parents (first_name, last_name, phone, email) VALUES
    ('Carlos', 'Vieira', '555-0101', 'carlos.vieira@email.com'),
    ('Ana', 'Vieira', '555-0102', 'ana.vieira@email.com'),
    ('Mike', 'Morgan', '555-0201', 'mike.morgan@email.com'),
    ('Pam', 'Morgan', '555-0202', 'pam.morgan@email.com'),
    ('David', 'Kerr', '555-0301', 'david.kerr@email.com'),
    ('Linda', 'Hegerberg', '555-0401', 'linda.hegerberg@email.com'),
    ('Jean', 'Renard', '555-0501', 'jean.renard@email.com');

INSERT INTO parents_players (parent_id, player_id) VALUES
    (1, 1),  -- Carlos Vieira -> Marta
    (2, 1),  -- Ana Vieira -> Marta
    (3, 2),  -- Mike Morgan -> Alex Morgan
    (4, 2),  -- Pam Morgan -> Alex Morgan
    (5, 3),  -- David Kerr -> Sam Kerr
    (6, 4),  -- Linda Hegerberg -> Ada Hegerberg
    (7, 5);  -- Jean Renard -> Wendie Renard

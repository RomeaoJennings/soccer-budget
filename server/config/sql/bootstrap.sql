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
    password_hash TEXT NOT NULL DEFAULT '',
    is_admin BOOLEAN NOT NULL DEFAULT 0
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

INSERT INTO parents (first_name, last_name, phone, email, is_admin) VALUES
    ('Carlos', 'Vieira', '555-0101', 'carlos.vieira@email.com', 1),
    ('Ana', 'Vieira', '555-0102', 'ana.vieira@email.com', 0),
    ('Mike', 'Morgan', '555-0201', 'mike.morgan@email.com', 0),
    ('Pam', 'Morgan', '555-0202', 'pam.morgan@email.com', 0),
    ('David', 'Kerr', '555-0301', 'david.kerr@email.com', 0),
    ('Linda', 'Hegerberg', '555-0401', 'linda.hegerberg@email.com', 0),
    ('Jean', 'Renard', '555-0501', 'jean.renard@email.com', 0);

INSERT INTO parents_players (parent_id, player_id) VALUES
    (1, 1),  -- Carlos Vieira -> Marta
    (1, 6),  -- Carlos Vieira -> Lucy Bronze
    (2, 1),  -- Ana Vieira -> Marta
    (3, 2),  -- Mike Morgan -> Alex Morgan
    (4, 2),  -- Pam Morgan -> Alex Morgan
    (5, 3),  -- David Kerr -> Sam Kerr
    (6, 4),  -- Linda Hegerberg -> Ada Hegerberg
    (7, 5);  -- Jean Renard -> Wendie Renard

CREATE TABLE IF NOT EXISTS teams (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS teams_players (
    team_id NOT NULL,
    player_id NOT NULL,
    PRIMARY KEY (team_id, player_id),
    FOREIGN KEY (team_id) REFERENCES teams(id),
    FOREIGN KEY (player_id) REFERENCES players(id)
);

CREATE TABLE IF NOT EXISTS teams_treasurers (
    team_id NOT NULL,
    parent_id NOT NULL,
    PRIMARY KEY (team_id, parent_id),
    FOREIGN KEY (team_id) REFERENCES teams(id),
    FOREIGN KEY (parent_id) REFERENCES parents(id)
);

INSERT INTO teams (name) VALUES
    ('Lightning'),
    ('Thunder'),
    ('Storm');

INSERT INTO teams_players (team_id, player_id) VALUES
    (1, 1),  -- Lightning: Marta
    (1, 2),  -- Lightning: Alex Morgan
    (1, 3),  -- Lightning: Sam Kerr
    (1, 7),  -- Lightning: Aitana Bonmati
    (1, 8),  -- Lightning: Rose Lavelle
    (2, 1),  -- Thunder: Marta
    (2, 4),  -- Thunder: Ada Hegerberg
    (2, 5),  -- Thunder: Wendie Renard
    (2, 9),  -- Thunder: Alexandra Popp
    (2, 10), -- Thunder: Christine Sinclair
    (3, 6);  -- Storm: Lucy Bronze

INSERT INTO teams_treasurers (team_id, parent_id) VALUES
    (1, 1),  -- Lightning treasurer: Carlos Vieira (child Marta on Lightning)
    (2, 6),  -- Thunder treasurer: Linda Hegerberg (child Ada on Thunder)
    (3, 1);  -- Storm treasurer: Carlos Vieira (child Lucy Bronze on Storm)

CREATE TABLE IF NOT EXISTS budgets (
    id INTEGER PRIMARY KEY,
    team_id INTEGER NOT NULL,
    name TEXT NOT NULL,
    FOREIGN KEY (team_id) REFERENCES teams(id)
);

CREATE TABLE IF NOT EXISTS budget_line_items (
    id INTEGER PRIMARY KEY,
    budget_id INTEGER NOT NULL,
    description TEXT NOT NULL,
    cost_cents INTEGER NOT NULL,
    FOREIGN KEY (budget_id) REFERENCES budgets(id)
);

CREATE TABLE IF NOT EXISTS budgets_players (
    budget_id INTEGER NOT NULL,
    player_id INTEGER NOT NULL,
    PRIMARY KEY (budget_id, player_id),
    FOREIGN KEY (budget_id) REFERENCES budgets(id),
    FOREIGN KEY (player_id) REFERENCES players(id)
);

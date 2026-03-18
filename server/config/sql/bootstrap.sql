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
    email TEXT NOT NULL UNIQUE,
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

CREATE TABLE IF NOT EXISTS invite_tokens (
    id INTEGER PRIMARY KEY,
    parent_id INTEGER NOT NULL UNIQUE,
    token TEXT NOT NULL UNIQUE,
    FOREIGN KEY (parent_id) REFERENCES parents(id)
);

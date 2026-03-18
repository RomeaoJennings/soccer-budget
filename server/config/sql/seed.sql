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

INSERT INTO parents (first_name, last_name, phone, email, password_hash, is_admin) VALUES
    ('Carlos', 'Vieira', '555-0101', 'carlos.vieira@email.com', '{password_hash}', 1),
    ('Ana', 'Vieira', '555-0102', 'ana.vieira@email.com', '{password_hash}', 0),
    ('Mike', 'Morgan', '555-0201', 'mike.morgan@email.com', '{password_hash}', 0),
    ('Pam', 'Morgan', '555-0202', 'pam.morgan@email.com', '{password_hash}', 0),
    ('David', 'Kerr', '555-0301', 'david.kerr@email.com', '{password_hash}', 0),
    ('Linda', 'Hegerberg', '555-0401', 'linda.hegerberg@email.com', '{password_hash}', 0),
    ('Jean', 'Renard', '555-0501', 'jean.renard@email.com', '{password_hash}', 0);

INSERT INTO parents_players (parent_id, player_id) VALUES
    (1, 1),  -- Carlos Vieira -> Marta
    (1, 6),  -- Carlos Vieira -> Lucy Bronze
    (2, 1),  -- Ana Vieira -> Marta
    (3, 2),  -- Mike Morgan -> Alex Morgan
    (4, 2),  -- Pam Morgan -> Alex Morgan
    (5, 3),  -- David Kerr -> Sam Kerr
    (6, 4),  -- Linda Hegerberg -> Ada Hegerberg
    (7, 5);  -- Jean Renard -> Wendie Renard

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

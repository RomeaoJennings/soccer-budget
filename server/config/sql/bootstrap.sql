CREATE TABLE IF NOT EXISTS players (
    id INTEGER PRIMARY KEY,
    first_name TEXT,
    last_name TEXT,
    number INTEGER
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

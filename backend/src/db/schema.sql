CREATE TABLE IF NOT EXISTS problems (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    has_nmr INTEGER NOT NULL DEFAULT 0 CHECK (has_nmr IN (0, 1)),
    has_mass INTEGER NOT NULL DEFAULT 0 CHECK (has_mass IN (0, 1)),
    ion_peak REAL,
    c INTEGER NOT NULL DEFAULT 0,
    h INTEGER NOT NULL DEFAULT 0,
    o INTEGER NOT NULL DEFAULT 0,
    n INTEGER NOT NULL DEFAULT 0,
    f INTEGER NOT NULL DEFAULT 0,
    si INTEGER NOT NULL DEFAULT 0,
    p INTEGER NOT NULL DEFAULT 0,
    s INTEGER NOT NULL DEFAULT 0,
    cl INTEGER NOT NULL DEFAULT 0,
    br INTEGER NOT NULL DEFAULT 0,
    i INTEGER NOT NULL DEFAULT 0,
    formula_text TEXT NOT NULL DEFAULT '',
    problem_desc TEXT NOT NULL,
    answer_desc TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS problem_images (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    problem_id INTEGER NOT NULL REFERENCES problems(id) ON DELETE CASCADE,
    kind TEXT NOT NULL CHECK (kind IN ('problem', 'answer')),
    filename TEXT NOT NULL,
    sort_order INTEGER NOT NULL DEFAULT 0
);

CREATE INDEX IF NOT EXISTS idx_problems_nmr_formula
    ON problems (has_nmr, c, h, o, n, f, si, p, s, cl, br, i);

CREATE INDEX IF NOT EXISTS idx_problems_mass_peak
    ON problems (has_mass, ion_peak);

CREATE INDEX IF NOT EXISTS idx_problem_images_lookup
    ON problem_images (problem_id, kind, sort_order);

CREATE INDEX IF NOT EXISTS idx_problem_images_filename
    ON problem_images (filename);

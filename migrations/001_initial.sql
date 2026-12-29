CREATE TABLE companies (
  id INTEGER PRIMARY KEY, dedup_key TEXT NOT NULL UNIQUE,
  name TEXT NOT NULL, phone TEXT, address TEXT NOT NULL, rating TEXT NOT NULL,
  reviews TEXT NOT NULL, website TEXT NOT NULL, card_url TEXT NOT NULL,
  city TEXT NOT NULL, niche TEXT NOT NULL, description TEXT NOT NULL,
  source TEXT NOT NULL DEFAULT 'yandex_maps', source_status TEXT NOT NULL,
  score INTEGER NOT NULL, status TEXT NOT NULL,
  created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP);
CREATE INDEX idx_companies_status ON companies(status, score);
CREATE TABLE messages (
  id INTEGER PRIMARY KEY, company_id INTEGER NOT NULL REFERENCES companies(id),
  text TEXT NOT NULL, approved INTEGER NOT NULL DEFAULT 0,
  created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP);
CREATE INDEX idx_messages_company ON messages(company_id);
CREATE TABLE orders (
  id INTEGER PRIMARY KEY, company_id INTEGER NOT NULL UNIQUE REFERENCES companies(id),
  price_rub INTEGER NOT NULL, created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP);
CREATE TABLE history (
  id INTEGER PRIMARY KEY, company_id INTEGER NOT NULL REFERENCES companies(id),
  action TEXT NOT NULL, created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP);

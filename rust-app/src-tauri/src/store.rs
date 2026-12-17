use std::{fs, io::Write, path::PathBuf};
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Article { pub id: String, pub body: String }
pub struct Store { root: PathBuf, db: Connection }
type R<T> = Result<T, String>;
fn err(e: impl std::fmt::Display) -> String { e.to_string() }
fn valid(id: &str) -> bool {
    !id.is_empty() && id.len() <= 100 && id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
}
impl Store {
    pub fn new(root: PathBuf, db: PathBuf) -> R<Self> {
        fs::create_dir_all(root.join("articles")).map_err(err)?;
        let db = Connection::open(db).map_err(err)?;
        db.execute_batch("CREATE VIRTUAL TABLE IF NOT EXISTS articles USING fts5(id UNINDEXED, body);").map_err(err)?;
        let mut s = Self { root, db };
        s.reindex()?;
        Ok(s)
    }
    pub fn reindex(&mut self) -> R<()> {
        let dir = self.root.join("articles");
        let tx = self.db.transaction().map_err(err)?;
        tx.execute("DELETE FROM articles", []).map_err(err)?;
        for entry in fs::read_dir(dir).map_err(err)? {
            let entry = entry.map_err(err)?;
            if !entry.file_type().map_err(err)?.is_file() { continue; }
            let path = entry.path();
            if path.extension().and_then(|s| s.to_str()) != Some("md") { continue; }
            let Some(id) = path.file_stem().and_then(|s| s.to_str()) else { continue; };
            if !valid(id) { continue; }
            let body = fs::read_to_string(&path).map_err(err)?;
            tx.execute("INSERT INTO articles(id,body) VALUES (?1,?2)", params![id,body]).map_err(err)?;
        }
        tx.commit().map_err(err)
    }
    pub fn search(&self, query: &str) -> R<Vec<Article>> {
        let mut stmt = self.db.prepare("SELECT id,body FROM articles WHERE instr(lower(id),lower(?1))>0 OR instr(lower(body),lower(?1))>0 OR ?1='' ORDER BY id").map_err(err)?;
        let rows = stmt.query_map([query], |r| Ok(Article{id:r.get(0)?,body:r.get(1)?})).map_err(err)?;
        rows.collect::<Result<Vec<_>,_>>().map_err(err)
    }
    pub fn save(&mut self, article: Article, expected: Option<String>) -> R<()> {
        if !valid(&article.id) { return Err("Use a lowercase ASCII slug (letters, numbers, hyphens, underscores).".into()); }
        let dir = self.root.join("articles");
        let path = dir.join(format!("{}.md", article.id));
        let previous = match fs::read_to_string(&path) {
            Ok(v) => Some(v),
            Err(e) if e.kind()==std::io::ErrorKind::NotFound => None,
            Err(e) => return Err(err(e)),
        };
        if previous != expected { return Err("Conflict: file changed on disk. Refresh before editing.".into()); }
        let mut tmp = tempfile::NamedTempFile::new_in(dir).map_err(err)?;
        tmp.write_all(article.body.as_bytes()).map_err(err)?;
        tmp.as_file().sync_all().map_err(err)?;
        if previous.is_none() { tmp.persist_noclobber(path).map_err(err)?; }
        else { tmp.persist(path).map_err(err)?; }
        self.reindex().map_err(|e| format!("File saved; index refresh failed: {e}"))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn file_roundtrip_conflict_and_search() {
        let t = tempfile::tempdir().unwrap();
        let mut s = Store::new(t.path().join("world"), t.path().join("cache.db")).unwrap();
        let a = Article{id:"vafige".into(),body:"# Vafige\nExample".into()};
        s.save(a.clone(),None).unwrap();
        assert_eq!(s.search("example").unwrap().len(),1);
        assert!(s.save(a.clone(),None).is_err());
        assert!(s.save(Article{id:"../escape".into(),body:"x".into()},None).is_err());
        s.save(Article{id:a.id.clone(),body:"changed".into()},Some(a.body)).unwrap();
        assert_eq!(s.search("changed").unwrap().len(),1);
    }
}

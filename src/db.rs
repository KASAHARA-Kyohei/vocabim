use std::{fs, path::PathBuf};

use anyhow::{Context, Result};
use rusqlite::{Connection, params};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Word {
    pub notion_id: String,
    pub word: String,
    pub meaning: String,
    pub part_of_speech: String,
    pub example: String,
    pub comment: String,
    pub importance: String,
    pub mistake_count: i64,
    pub perfect: bool,
    pub notion_updated_at: String,
}

pub fn database_path() -> Result<PathBuf> {
    let data_dir = dirs::data_local_dir()
        .context("ローカルデータディレクトリを特定できませんでした")?
        .join("vocabim");
    fs::create_dir_all(&data_dir).with_context(|| {
        format!(
            "SQLite保存用ディレクトリを作成できませんでした: {}",
            data_dir.display()
        )
    })?;
    Ok(data_dir.join("vocabim.sqlite3"))
}

pub fn open(path: &PathBuf) -> Result<Connection> {
    let connection = Connection::open(path)
        .with_context(|| format!("SQLiteを開けませんでした: {}", path.display()))?;
    initialize(&connection)?;
    Ok(connection)
}

pub fn initialize(connection: &Connection) -> Result<()> {
    connection
        .execute_batch(
            "
            CREATE TABLE IF NOT EXISTS words (
                notion_id TEXT PRIMARY KEY NOT NULL,
                word TEXT NOT NULL,
                meaning TEXT NOT NULL,
                part_of_speech TEXT NOT NULL DEFAULT '',
                example TEXT NOT NULL DEFAULT '',
                comment TEXT NOT NULL DEFAULT '',
                importance TEXT NOT NULL DEFAULT '',
                mistake_count INTEGER NOT NULL DEFAULT 0,
                perfect INTEGER NOT NULL DEFAULT 0,
                notion_updated_at TEXT NOT NULL
            );
            ",
        )
        .context("SQLiteテーブルを初期化できませんでした")?;
    Ok(())
}

pub fn upsert_words(connection: &mut Connection, words: &[Word]) -> Result<()> {
    let transaction = connection
        .transaction()
        .context("SQLiteトランザクションを開始できませんでした")?;
    {
        let mut statement = transaction
            .prepare(
                "
                INSERT INTO words (
                    notion_id, word, meaning, part_of_speech, example, comment,
                    importance, mistake_count, perfect, notion_updated_at
                ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
                ON CONFLICT(notion_id) DO UPDATE SET
                    word = excluded.word,
                    meaning = excluded.meaning,
                    part_of_speech = excluded.part_of_speech,
                    example = excluded.example,
                    comment = excluded.comment,
                    importance = excluded.importance,
                    mistake_count = excluded.mistake_count,
                    perfect = excluded.perfect,
                    notion_updated_at = excluded.notion_updated_at
                ",
            )
            .context("SQLite UPSERT文を準備できませんでした")?;

        for word in words {
            statement
                .execute(params![
                    word.notion_id,
                    word.word,
                    word.meaning,
                    word.part_of_speech,
                    word.example,
                    word.comment,
                    word.importance,
                    word.mistake_count,
                    i64::from(word.perfect),
                    word.notion_updated_at,
                ])
                .with_context(|| format!("単語を保存できませんでした: {}", word.word))?;
        }
    }
    transaction
        .commit()
        .context("SQLiteトランザクションを確定できませんでした")?;
    Ok(())
}

pub fn load_words(connection: &Connection) -> Result<Vec<Word>> {
    let mut statement = connection
        .prepare(
            "
            SELECT notion_id, word, meaning, part_of_speech, example, comment,
                   importance, mistake_count, perfect, notion_updated_at
            FROM words
            ORDER BY word COLLATE NOCASE, notion_id
            ",
        )
        .context("SQLite読み込み文を準備できませんでした")?;
    let rows = statement
        .query_map([], |row| {
            Ok(Word {
                notion_id: row.get(0)?,
                word: row.get(1)?,
                meaning: row.get(2)?,
                part_of_speech: row.get(3)?,
                example: row.get(4)?,
                comment: row.get(5)?,
                importance: row.get(6)?,
                mistake_count: row.get(7)?,
                perfect: row.get::<_, i64>(8)? != 0,
                notion_updated_at: row.get(9)?,
            })
        })
        .context("SQLiteから単語を読み込めませんでした")?;
    rows.collect::<rusqlite::Result<Vec<_>>>()
        .context("SQLiteの単語データを読み取れませんでした")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn word(id: &str, spelling: &str, meaning: &str) -> Word {
        Word {
            notion_id: id.to_owned(),
            word: spelling.to_owned(),
            meaning: meaning.to_owned(),
            part_of_speech: String::new(),
            example: String::new(),
            comment: String::new(),
            importance: String::new(),
            mistake_count: 0,
            perfect: false,
            notion_updated_at: "2026-01-01T00:00:00.000Z".to_owned(),
        }
    }

    #[test]
    fn upsert_and_load_words_in_alphabetical_order() {
        let mut connection = Connection::open_in_memory().unwrap();
        initialize(&connection).unwrap();
        upsert_words(
            &mut connection,
            &[word("2", "zebra", "しまうま"), word("1", "Apple", "りんご")],
        )
        .unwrap();
        upsert_words(&mut connection, &[word("1", "Apple", "林檎")]).unwrap();

        let words = load_words(&connection).unwrap();
        assert_eq!(words.len(), 2);
        assert_eq!(words[0].word, "Apple");
        assert_eq!(words[0].meaning, "林檎");
        assert_eq!(words[1].word, "zebra");
    }
}

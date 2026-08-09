use std::env;

use anyhow::{Context, Result, bail};
use reqwest::blocking::Client;
use serde::Deserialize;
use serde_json::{Map, Value, json};

use crate::db::Word;

const DATA_SOURCE_ID: &str = "c932e11b-8631-83c8-8d0d-07144d1f9846";
const NOTION_VERSION: &str = "2026-03-11";
const QUERY_URL_PREFIX: &str = "https://api.notion.com/v1/data_sources/";

#[derive(Debug, Deserialize)]
struct QueryResponse {
    results: Vec<Value>,
    has_more: bool,
    next_cursor: Option<String>,
}

pub fn fetch_words() -> Result<Vec<Word>> {
    let token = env::var("NOTION_TOKEN").context(
        "NOTION_TOKENが設定されていません。Notion Integration Tokenを環境変数に設定してください",
    )?;
    let client = Client::builder()
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .context("Notion APIクライアントを初期化できませんでした")?;
    let url = format!("{QUERY_URL_PREFIX}{DATA_SOURCE_ID}/query");
    let mut cursor: Option<String> = None;
    let mut words = Vec::new();

    loop {
        let body = query_body(cursor.as_deref());

        let response = client
            .post(&url)
            .bearer_auth(&token)
            .header("Notion-Version", NOTION_VERSION)
            .header("Content-Type", "application/json")
            .json(&body)
            .send()
            .context(
                "Notion APIへ接続できませんでした。ネットワークとNOTION_TOKENを確認してください",
            )?;
        let status = response.status();
        let response_text = response
            .text()
            .context("Notion APIの応答を読み取れませんでした")?;
        if !status.is_success() {
            bail!("Notion APIエラー ({status}): {response_text}");
        }
        let page: QueryResponse = serde_json::from_str(&response_text)
            .context("Notion APIの応答形式を解析できませんでした")?;
        words.extend(
            page.results
                .iter()
                .map(parse_page)
                .collect::<Result<Vec<_>>>()?,
        );

        if !page.has_more {
            break;
        }
        cursor = Some(
            page.next_cursor
                .context("Notion APIのページネーションカーソルがありません")?,
        );
    }

    Ok(words)
}

fn query_body(cursor: Option<&str>) -> Value {
    let mut body = json!({ "page_size": 100 });
    if let Some(cursor) = cursor {
        body["start_cursor"] = Value::String(cursor.to_owned());
    }
    body
}

fn parse_page(page: &Value) -> Result<Word> {
    let notion_id = required_string(page, "id")?;
    let notion_updated_at = required_string(page, "last_edited_time")?;
    let properties = page
        .get("properties")
        .and_then(Value::as_object)
        .context("Notionページのpropertiesがありません")?;

    let word = required_property_text(properties, "英単語", &notion_id)?;
    let meaning = required_property_text(properties, "意味（入力必須）", &notion_id)?;

    Ok(Word {
        notion_id,
        word,
        meaning,
        part_of_speech: optional_property_text(properties, "品詞"),
        example: optional_property_text(properties, "例文"),
        comment: optional_property_text(properties, "一言コメント"),
        importance: optional_property_text(properties, "重要度"),
        mistake_count: optional_property_number(properties, "間違えた回数"),
        perfect: optional_property_checkbox(properties, "完璧⭕️"),
        notion_updated_at,
    })
}

fn required_string(value: &Value, key: &str) -> Result<String> {
    value
        .get(key)
        .and_then(Value::as_str)
        .filter(|text| !text.trim().is_empty())
        .map(str::to_owned)
        .with_context(|| format!("Notionページの必須フィールド `{key}` が空です"))
}

fn required_property_text(
    properties: &Map<String, Value>,
    name: &str,
    notion_id: &str,
) -> Result<String> {
    let text = properties
        .get(name)
        .map(property_text)
        .filter(|text| !text.trim().is_empty());
    text.with_context(|| {
        format!("Notionページ {notion_id} の必須プロパティ `{name}` が空、または見つかりません")
    })
}

fn optional_property_text(properties: &Map<String, Value>, name: &str) -> String {
    properties.get(name).map_or_else(String::new, property_text)
}

fn optional_property_number(properties: &Map<String, Value>, name: &str) -> i64 {
    properties
        .get(name)
        .and_then(|property| property.get("number"))
        .and_then(Value::as_i64)
        .unwrap_or_default()
}

fn optional_property_checkbox(properties: &Map<String, Value>, name: &str) -> bool {
    properties
        .get(name)
        .and_then(|property| property.get("checkbox"))
        .and_then(Value::as_bool)
        .unwrap_or(false)
}

fn property_text(property: &Value) -> String {
    let property_type = property
        .get("type")
        .and_then(Value::as_str)
        .unwrap_or_default();
    match property_type {
        "title" | "rich_text" => property
            .get(property_type)
            .and_then(Value::as_array)
            .map(|parts| {
                parts
                    .iter()
                    .filter_map(|part| part.get("plain_text").and_then(Value::as_str))
                    .collect::<String>()
            })
            .unwrap_or_default(),
        "select" | "status" => property
            .get(property_type)
            .and_then(|value| value.get("name"))
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned(),
        "multi_select" => property
            .get("multi_select")
            .and_then(Value::as_array)
            .map(|values| {
                values
                    .iter()
                    .filter_map(|value| value.get("name").and_then(Value::as_str))
                    .collect::<Vec<_>>()
                    .join("、")
            })
            .unwrap_or_default(),
        "number" => property
            .get("number")
            .filter(|value| !value.is_null())
            .map(ToString::to_string)
            .unwrap_or_default(),
        "checkbox" => property
            .get("checkbox")
            .and_then(Value::as_bool)
            .map(|value| value.to_string())
            .unwrap_or_default(),
        "formula" => property
            .get("formula")
            .and_then(
                |formula| match formula.get("type").and_then(Value::as_str) {
                    Some("string") => formula
                        .get("string")
                        .and_then(Value::as_str)
                        .map(str::to_owned),
                    Some("number") => formula
                        .get("number")
                        .filter(|value| !value.is_null())
                        .map(ToString::to_string),
                    Some("boolean") => formula
                        .get("boolean")
                        .and_then(Value::as_bool)
                        .map(|value| value.to_string()),
                    _ => None,
                },
            )
            .unwrap_or_default(),
        _ => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_supported_property_values() {
        let page = json!({
            "id": "page-1",
            "last_edited_time": "2026-08-09T00:00:00.000Z",
            "properties": {
                "英単語": { "type": "title", "title": [{ "plain_text": "attendee" }] },
                "意味（入力必須）": { "type": "rich_text", "rich_text": [{ "plain_text": "出席者、" }, { "plain_text": "参加者" }] },
                "品詞": { "type": "multi_select", "multi_select": [{ "name": "名詞" }, { "name": "可算" }] },
                "例文": { "type": "rich_text", "rich_text": [{ "plain_text": "Attendees register." }] },
                "一言コメント": { "type": "rich_text", "rich_text": [{ "plain_text": "会議で使う" }] },
                "重要度": { "type": "select", "select": { "name": "高" } },
                "間違えた回数": { "type": "number", "number": 3 },
                "完璧⭕️": { "type": "checkbox", "checkbox": true }
            }
        });

        let word = parse_page(&page).unwrap();
        assert_eq!(word.word, "attendee");
        assert_eq!(word.meaning, "出席者、参加者");
        assert_eq!(word.part_of_speech, "名詞、可算");
        assert_eq!(word.mistake_count, 3);
        assert!(word.perfect);
    }

    #[test]
    fn missing_optional_properties_use_defaults() {
        let page = json!({
            "id": "page-1",
            "last_edited_time": "2026-08-09T00:00:00.000Z",
            "properties": {
                "英単語": { "type": "title", "title": [{ "plain_text": "word" }] },
                "意味（入力必須）": { "type": "rich_text", "rich_text": [{ "plain_text": "意味" }] }
            }
        });

        let word = parse_page(&page).unwrap();
        assert_eq!(word.example, "");
        assert_eq!(word.mistake_count, 0);
        assert!(!word.perfect);
    }

    #[test]
    fn missing_required_property_is_an_error() {
        let page = json!({
            "id": "page-1",
            "last_edited_time": "2026-08-09T00:00:00.000Z",
            "properties": {
                "英単語": { "type": "title", "title": [{ "plain_text": "word" }] }
            }
        });

        assert!(parse_page(&page).is_err());
    }

    #[test]
    fn query_body_uses_only_supported_pagination_fields() {
        let body = query_body(Some("next-page"));
        assert_eq!(body["page_size"], 100);
        assert_eq!(body["start_cursor"], "next-page");
        assert!(body.get("in_trash").is_none());
    }
}

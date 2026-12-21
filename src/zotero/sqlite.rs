//! Read a Zotero data directory. The database is copied to a temporary folder and the copy is
//! queried, so Zotero can be running and nothing in its folder is opened for writing.
use super::*;
use rusqlite::{Connection, OpenFlags};

fn open_copy(dir: &Path) -> Result<(tempfile::TempDir, Connection)> {
    let tmp = tempfile::tempdir()?;
    for name in [
        "zotero.sqlite",
        "zotero.sqlite-wal",
        "zotero.sqlite-journal",
    ] {
        let from = dir.join(name);
        if from.is_file() {
            fs::copy(&from, tmp.path().join(name))
                .with_context(|| format!("Cannot copy {}", from.display()))?;
        }
    }
    // Opening the copy read-write lets SQLite fold in a write-ahead log that came with it.
    let conn = Connection::open_with_flags(
        tmp.path().join("zotero.sqlite"),
        OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )?;
    conn.pragma_update(None, "query_only", true)?;
    Ok((tmp, conn))
}

fn rows<T>(
    conn: &Connection,
    sql: &str,
    read: impl Fn(&rusqlite::Row) -> rusqlite::Result<T>,
) -> Result<Vec<T>> {
    let mut statement = conn
        .prepare(sql)
        .with_context(|| format!("Unexpected Zotero database layout: {sql}"))?;
    let out = statement
        .query_map([], |r| read(r))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(out)
}
fn has_table(conn: &Connection, name: &str) -> bool {
    conn.query_row("SELECT 1 FROM sqlite_master WHERE name=?1", [name], |_| {
        Ok(())
    })
    .is_ok()
}
type Text = Option<String>;

pub(super) fn read(dir: &Path, options: &Options) -> Result<Source> {
    let (_tmp, conn) = open_copy(dir)?;
    let conn = &conn;
    let groups = if has_table(conn, "groups") {
        "LEFT JOIN groups g USING(libraryID)"
    } else {
        "LEFT JOIN (SELECT NULL libraryID, NULL groupID, NULL name) g USING(libraryID)"
    };
    // Library id -> (stable prefix, name).
    let mut libraries: HashMap<i64, (String, String)> = HashMap::new();
    for (id, kind, group, name) in rows(
        conn,
        &format!("SELECT libraryID, type, g.groupID, g.name FROM libraries {groups}"),
        |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, Option<i64>>(2)?,
                r.get::<_, Text>(3)?,
            ))
        },
    )? {
        let (prefix, name) = match kind.as_str() {
            "user" => ("u".to_owned(), "My Library".to_owned()),
            "group" => (
                format!("g{}", group.unwrap_or(id)),
                name.unwrap_or_else(|| "Group library".into()),
            ),
            _ => continue,
        };
        if options.libraries.is_empty()
            || options
                .libraries
                .iter()
                .any(|l| l.eq_ignore_ascii_case(&name))
        {
            libraries.insert(id, (prefix, name));
        }
    }
    ensure!(
        !libraries.is_empty(),
        "No Zotero library matches {:?}",
        options.libraries
    );

    struct Row {
        library: i64,
        key: String,
        kind: String,
    }
    let mut all: HashMap<i64, Row> = HashMap::new();
    for (id, library, key, kind) in rows(
        conn,
        "SELECT itemID, libraryID, key, typeName FROM items JOIN itemTypes USING(itemTypeID)
         WHERE itemID NOT IN (SELECT itemID FROM deletedItems)",
        |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
            ))
        },
    )? {
        if libraries.contains_key(&library) {
            all.insert(id, Row { library, key, kind });
        }
    }
    let uid = |id: i64| {
        all.get(&id)
            .map(|r| format!("{}:{}", libraries[&r.library].0, r.key))
    };

    let field_table = if has_table(conn, "fieldsCombined") {
        "fieldsCombined"
    } else {
        "fields"
    };
    let mut fields: HashMap<i64, BTreeMap<String, String>> = HashMap::new();
    for (id, name, value) in rows(
        conn,
        &format!(
            "SELECT itemID, fieldName, value FROM itemData JOIN {field_table} USING(fieldID) JOIN itemDataValues USING(valueID)"
        ),
        |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, rusqlite::types::Value>(2)?,
            ))
        },
    )? {
        let value = match value {
            rusqlite::types::Value::Text(s) => s,
            rusqlite::types::Value::Integer(n) => n.to_string(),
            rusqlite::types::Value::Real(n) => n.to_string(),
            _ => continue,
        };
        fields.entry(id).or_default().insert(name, value);
    }
    let mut creators: HashMap<i64, Vec<Creator>> = HashMap::new();
    for (id, first, last, role) in rows(
        conn,
        "SELECT itemID, firstName, lastName, creatorType FROM itemCreators JOIN creators USING(creatorID)
         JOIN creatorTypes USING(creatorTypeID) ORDER BY itemID, orderIndex",
        |r| Ok((r.get::<_, i64>(0)?, r.get::<_, Text>(1)?, r.get::<_, Text>(2)?, r.get::<_, String>(3)?)),
    )? {
        let name = one_line(&format!("{} {}", first.unwrap_or_default(), last.unwrap_or_default()));
        creators.entry(id).or_default().push(Creator { name, role });
    }
    let mut tags: HashMap<i64, Vec<String>> = HashMap::new();
    for (id, name, kind) in rows(
        conn,
        "SELECT itemID, name, type FROM itemTags JOIN tags USING(tagID) ORDER BY itemID, name",
        |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, i64>(2)?,
            ))
        },
    )? {
        if kind == 0 || options.auto_tags {
            tags.entry(id).or_default().push(name);
        }
    }

    let deleted = if has_table(conn, "deletedCollections") {
        "WHERE collectionID NOT IN (SELECT collectionID FROM deletedCollections)"
    } else {
        ""
    };
    let raw = rows(
        conn,
        &format!(
            "SELECT collectionID, collectionName, parentCollectionID, libraryID, key FROM collections {deleted} ORDER BY collectionName, key"
        ),
        |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, Option<i64>>(2)?,
                r.get::<_, i64>(3)?,
                r.get::<_, String>(4)?,
            ))
        },
    )?;
    // A collection inside a deleted one is gone too.
    let parents: HashMap<i64, Option<i64>> = raw.iter().map(|c| (c.0, c.2)).collect();
    let alive = |mut id: i64| {
        for _ in 0..64 {
            match parents.get(&id) {
                Some(Some(parent)) => id = *parent,
                Some(None) => return true,
                None => return false,
            }
        }
        false
    };
    let mut collection_uid: HashMap<i64, String> = HashMap::new();
    let mut collections = Vec::new();
    for (id, _, _, library, key) in &raw {
        if let Some((prefix, _)) = libraries.get(library).filter(|_| alive(*id)) {
            collection_uid.insert(*id, format!("{prefix}:{key}"));
        }
    }
    for (id, name, parent, library, _) in raw {
        if let Some(uid) = collection_uid.get(&id) {
            collections.push(Collection {
                uid: uid.clone(),
                name,
                parent: parent.and_then(|p| collection_uid.get(&p).cloned()),
                library: libraries[&library].1.clone(),
            });
        }
    }
    let mut member: HashMap<i64, Vec<String>> = HashMap::new();
    for (collection, item) in rows(
        conn,
        "SELECT collectionID, itemID FROM collectionItems ORDER BY collectionID, orderIndex",
        |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?)),
    )? {
        if let Some(uid) = collection_uid.get(&collection) {
            member.entry(item).or_default().push(uid.clone());
        }
    }

    let mut annotations: HashMap<i64, Vec<Annotation>> = HashMap::new();
    if has_table(conn, "itemAnnotations") {
        // Zotero writes dates as "2026-11-22 22:57:40", in UTC.
        for (id, parent, text, comment, label, position, added) in rows(
            conn,
            "SELECT a.itemID, a.parentItemID, a.text, a.comment, a.pageLabel, a.position,
                    strftime('%Y-%m-%dT%H:%M:%SZ', i.dateAdded)
             FROM itemAnnotations a LEFT JOIN items i ON i.itemID = a.itemID
             ORDER BY a.parentItemID, a.sortIndex, a.itemID",
            |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, i64>(1)?,
                    r.get::<_, Text>(2)?,
                    r.get::<_, Text>(3)?,
                    r.get::<_, Text>(4)?,
                    r.get::<_, Text>(5)?,
                    r.get::<_, Text>(6)?,
                ))
            },
        )? {
            let Some(uid) = uid(id) else { continue };
            // A PDF position names the page; an EPUB one names the chapter, as the even
            // step after /6/ in its CFI.
            let position = position.unwrap_or_default();
            let page_index = serde_json::from_str::<serde_json::Value>(&position)
                .ok()
                .and_then(|p| {
                    p["pageIndex"].as_u64().or_else(|| {
                        let step = p["value"].as_str()?.strip_prefix("epubcfi(/6/")?;
                        let digits: String =
                            step.chars().take_while(char::is_ascii_digit).collect();
                        (digits.parse::<u64>().ok()? / 2).checked_sub(1)
                    })
                })
                .map(|n| n as usize);
            annotations.entry(parent).or_default().push(Annotation {
                uid,
                text: text.unwrap_or_default(),
                comment: comment.unwrap_or_default(),
                page_label: label.unwrap_or_default(),
                page_index,
                created: added,
            });
        }
    }

    let user_id: Option<i64> = has_table(conn, "settings")
        .then(|| {
            conn.query_row(
                "SELECT value FROM settings WHERE setting='account' AND key='userID'",
                [],
                |r| r.get(0),
            )
            .ok()
        })
        .flatten();
    // Children whose parent is in the trash are in the trash too.
    let parent_ok = |parent: Option<i64>| parent.is_none_or(|p| all.contains_key(&p));
    let mut attachments: HashMap<Option<i64>, Vec<(i64, Attachment)>> = HashMap::new();
    for (id, parent, mode, content_type, path, hash) in rows(
        conn,
        "SELECT itemID, parentItemID, linkMode, contentType, path, storageHash FROM itemAttachments ORDER BY itemID",
        |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, Option<i64>>(1)?,
                r.get::<_, Option<i64>>(2)?,
                r.get::<_, Text>(3)?,
                r.get::<_, Text>(4)?,
                r.get::<_, Text>(5)?,
            ))
        },
    )? {
        let (Some(row), true) = (all.get(&id), parent_ok(parent)) else {
            continue;
        };
        let own = fields.get(&id);
        let get = |name: &str| own.and_then(|f| f.get(name)).cloned();
        let path = path.filter(|p| !p.is_empty());
        let file = path.as_deref().and_then(|p| {
            if let Some(name) = p.strip_prefix("storage:") {
                Some(dir.join("storage").join(&row.key).join(name))
            } else if let Some(relative) = p.strip_prefix("attachments:") {
                options
                    .attachment_base
                    .as_ref()
                    .map(|base| base.join(relative))
            } else {
                Some(PathBuf::from(p))
            }
        });
        let web_page = content_type
            .as_deref()
            .is_some_and(|t| t == "text/html" || t == "application/xhtml+xml");
        let kind = match (mode, &path) {
            (Some(3), _) | (_, None) => AttachmentKind::Link,
            (Some(0 | 1), _) if web_page => AttachmentKind::Snapshot,
            _ => AttachmentKind::File,
        };
        attachments.entry(parent).or_default().push((
            id,
            Attachment {
                uid: uid(id).unwrap(),
                title: get("title").unwrap_or_default(),
                kind,
                file: if kind == AttachmentKind::File {
                    file
                } else {
                    None
                },
                linked: mode == Some(2),
                // Only files Zotero itself stores can be fetched from its servers.
                remote: (kind == AttachmentKind::File && matches!(mode, Some(0 | 1)))
                    .then(|| {
                        let prefix = &libraries[&row.library].0;
                        match prefix.strip_prefix('g') {
                            Some(group) => Some(format!("groups/{group}/items/{}", row.key)),
                            None => user_id.map(|id| format!("users/{id}/items/{}", row.key)),
                        }
                    })
                    .flatten(),
                md5: hash.filter(|h| h.len() == 32),
                url: get("url"),
                annotations: annotations.remove(&id).unwrap_or_default(),
            },
        ));
    }
    // A note belongs to its parent work. A file can carry a note of its own, which joins the
    // notes of the work the file is attached to.
    let mut notes: HashMap<Option<i64>, Vec<(i64, String, String)>> = HashMap::new();
    for (id, parent, note, title) in rows(
        conn,
        "SELECT n.itemID, coalesce(n.parentItemID, a.parentItemID), n.note, n.title, a.itemID IS NOT NULL
         FROM itemNotes n LEFT JOIN itemAttachments a ON a.itemID = n.itemID ORDER BY n.itemID",
        |r| {
            let own_file: bool = r.get(4)?;
            let parent: Option<i64> = r.get(1)?;
            let id: i64 = r.get(0)?;
            Ok((id, parent.or(own_file.then_some(id)), r.get::<_, Text>(2)?, r.get::<_, Text>(3)?))
        },
    )? {
        let text = html::to_markdown(&note.unwrap_or_default());
        if all.contains_key(&id) && parent_ok(parent) && !text.is_empty() {
            notes.entry(parent).or_default().push((id, text, title.unwrap_or_default()));
        }
    }
    let mut related: HashMap<i64, Vec<String>> = HashMap::new();
    if has_table(conn, "itemRelations") {
        for (id, object) in rows(
            conn,
            "SELECT itemID, object FROM itemRelations JOIN relationPredicates USING(predicateID) WHERE predicate='dc:relation' ORDER BY itemID, object",
            |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)),
        )? {
            // The link names the other item's library: …/groups/77/items/KEY or …/users/…/items/KEY.
            let parts: Vec<&str> = object.split('/').collect();
            if let (true, [.., kind, library, "items", key]) =
                (all.contains_key(&id), parts.as_slice())
            {
                let prefix = if *kind == "groups" {
                    format!("g{library}")
                } else {
                    "u".into()
                };
                related
                    .entry(id)
                    .or_default()
                    .push(format!("{prefix}:{key}"));
            }
        }
    }

    let mut ids: Vec<i64> = all.keys().copied().collect();
    ids.sort();
    let mut items = Vec::new();
    for id in ids {
        let row = &all[&id];
        let mut item = Item {
            uid: uid(id).unwrap(),
            library: libraries[&row.library].1.clone(),
            kind: row.kind.clone(),
            fields: fields.remove(&id).unwrap_or_default(),
            creators: creators.remove(&id).unwrap_or_default(),
            tags: tags.remove(&id).unwrap_or_default(),
            collections: member.remove(&id).unwrap_or_default(),
            related: related.remove(&id).unwrap_or_default(),
            ..Default::default()
        };
        match row.kind.as_str() {
            "annotation" => continue,
            "attachment" => {
                // Only a file added on its own is a work; the rest hang off their parent.
                let Some(list) = attachments.get_mut(&None) else {
                    continue;
                };
                let Some(at) = list.iter().position(|(a, _)| *a == id) else {
                    continue;
                };
                let attachment = list.remove(at).1;
                item.title = attachment.title.clone();
                if item.title.is_empty() {
                    item.title = attachment
                        .file
                        .as_ref()
                        .and_then(|p| p.file_stem())
                        .map(|s| s.to_string_lossy().into_owned())
                        .unwrap_or_default();
                }
                item.attachments.push(attachment);
                item.notes = notes
                    .remove(&Some(id))
                    .unwrap_or_default()
                    .into_iter()
                    .map(|(_, text, _)| text)
                    .collect();
            }
            "note" => {
                let Some(list) = notes.get_mut(&None) else {
                    continue;
                };
                let Some(at) = list.iter().position(|(n, _, _)| *n == id) else {
                    continue;
                };
                let (_, text, title) = list.remove(at);
                item.title = if title.is_empty() {
                    text.lines()
                        .next()
                        .unwrap_or_default()
                        .trim_start_matches(['#', ' '])
                        .to_owned()
                } else {
                    title
                };
                item.notes.push(text);
            }
            _ => {
                item.title = ["title", "caseName", "nameOfAct", "subject", "shortTitle"]
                    .iter()
                    .find_map(|f| item.fields.get(*f).filter(|s| !s.trim().is_empty()))
                    .cloned()
                    .unwrap_or_default();
                item.attachments = attachments
                    .remove(&Some(id))
                    .unwrap_or_default()
                    .into_iter()
                    .map(|(_, a)| a)
                    .collect();
                item.notes = notes
                    .remove(&Some(id))
                    .unwrap_or_default()
                    .into_iter()
                    .map(|(_, text, _)| text)
                    .collect();
            }
        }
        if item.title.trim().is_empty() {
            item.title = "Untitled".into();
        }
        items.push(item);
    }
    Ok(Source {
        items,
        collections,
        caveats: Vec::new(),
        home: Some(dir.to_owned()),
    })
}

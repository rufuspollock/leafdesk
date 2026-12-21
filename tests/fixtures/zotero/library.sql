-- A small invented Zotero library for the import tests. Only the tables and columns the
-- importer reads are here. {LINKED} is replaced with the path of a file outside Zotero.
CREATE TABLE libraries (libraryID INTEGER PRIMARY KEY, type TEXT NOT NULL);
CREATE TABLE groups (groupID INTEGER PRIMARY KEY, libraryID INT NOT NULL, name TEXT NOT NULL);
CREATE TABLE itemTypes (itemTypeID INTEGER PRIMARY KEY, typeName TEXT);
CREATE TABLE items (itemID INTEGER PRIMARY KEY, itemTypeID INT NOT NULL, libraryID INT NOT NULL, key TEXT NOT NULL, dateAdded TIMESTAMP DEFAULT '2024-03-05 06:07:08');
CREATE TABLE deletedItems (itemID INTEGER PRIMARY KEY);
CREATE TABLE fieldsCombined (fieldID INT PRIMARY KEY, fieldName TEXT NOT NULL);
CREATE TABLE itemDataValues (valueID INTEGER PRIMARY KEY, value);
CREATE TABLE itemData (itemID INT, fieldID INT, valueID INT, PRIMARY KEY (itemID, fieldID));
CREATE TABLE creatorTypes (creatorTypeID INTEGER PRIMARY KEY, creatorType TEXT);
CREATE TABLE creators (creatorID INTEGER PRIMARY KEY, firstName TEXT, lastName TEXT);
CREATE TABLE itemCreators (itemID INT, creatorID INT, creatorTypeID INT, orderIndex INT);
CREATE TABLE tags (tagID INTEGER PRIMARY KEY, name TEXT NOT NULL);
CREATE TABLE itemTags (itemID INT, tagID INT, type INT NOT NULL);
CREATE TABLE collections (collectionID INTEGER PRIMARY KEY, collectionName TEXT NOT NULL, parentCollectionID INT, libraryID INT NOT NULL, key TEXT NOT NULL);
CREATE TABLE deletedCollections (collectionID INTEGER PRIMARY KEY);
CREATE TABLE collectionItems (collectionID INT, itemID INT, orderIndex INT DEFAULT 0);
CREATE TABLE itemAttachments (itemID INTEGER PRIMARY KEY, parentItemID INT, linkMode INT, contentType TEXT, path TEXT, storageHash TEXT);
CREATE TABLE settings (setting TEXT, key TEXT, value, PRIMARY KEY (setting, key));
CREATE TABLE itemNotes (itemID INTEGER PRIMARY KEY, parentItemID INT, note TEXT, title TEXT);
CREATE TABLE itemAnnotations (itemID INTEGER PRIMARY KEY, parentItemID INT NOT NULL, type INTEGER NOT NULL, text TEXT, comment TEXT, color TEXT, pageLabel TEXT, sortIndex TEXT NOT NULL, position TEXT NOT NULL, isExternal INT NOT NULL DEFAULT 0);
CREATE TABLE relationPredicates (predicateID INTEGER PRIMARY KEY, predicate TEXT);
CREATE TABLE itemRelations (itemID INT, predicateID INT, object TEXT);

INSERT INTO libraries VALUES (1, 'user'), (2, 'group');
INSERT INTO groups VALUES (77, 2, 'Reading Circle');
INSERT INTO itemTypes VALUES (1, 'book'), (2, 'journalArticle'), (3, 'attachment'), (4, 'note'), (5, 'annotation'), (6, 'webpage');
INSERT INTO fieldsCombined VALUES (1, 'title'), (2, 'date'), (3, 'DOI'), (4, 'ISBN'), (5, 'url'), (6, 'abstractNote'), (7, 'publicationTitle'), (8, 'publisher');
INSERT INTO creatorTypes VALUES (1, 'author'), (2, 'editor');
INSERT INTO relationPredicates VALUES (1, 'dc:relation'), (2, 'owl:sameAs');

INSERT INTO items (itemID, itemTypeID, libraryID, key) VALUES
  (1, 1, 1, 'BOOK0001'),   -- a book with an EPUB, a PDF, a saved web page and a note
  (2, 3, 1, 'ATTEPUB1'),
  (3, 3, 1, 'ATTPDF01'),
  (4, 3, 1, 'ATTHTML1'),
  (5, 4, 1, 'NOTECHLD'),
  (6, 2, 1, 'ARTICLE1'),   -- an article whose file also exists elsewhere on disk
  (7, 3, 1, 'ATTMD001'),
  (8, 3, 1, 'ATTMISS1'),   -- a file Zotero lists but never downloaded
  (9, 3, 1, 'ATTLINK1'),   -- a link with no file
  (10, 5, 1, 'ANNOT010'),
  (11, 5, 1, 'ANNOT011'),
  (12, 5, 1, 'ANNOT012'),
  (13, 5, 1, 'ANNOT013'),
  (14, 3, 1, 'LINKED01'),  -- a file on its own that Zotero only points at
  (15, 4, 1, 'NOTE0001'),  -- a note on its own
  (16, 6, 1, 'WEBPAGE1'),
  (17, 1, 1, 'TRASHED1'),  -- in the trash, with a child that is not itself marked deleted
  (18, 3, 1, 'ATTTRASH'),
  (19, 1, 2, 'GROUPBK1'),  -- a book in a group library
  (20, 3, 2, 'GRPTXT01');
INSERT INTO deletedItems VALUES (17);

INSERT INTO itemDataValues VALUES
  (1, 'The Walled Garden'), (2, '2021-03-00 March 2021'), (3, '978-1-23456-789-7'), (4, 'Hinge & Gate Press'),
  (5, 'A year spent watching one wall.'), (6, 'Moths at Dusk'), (7, '2019-00-00 2019'), (8, '10.1234/moths'),
  (9, 'Journal of Small Hours'), (10, 'https://example.org/moths'), (11, 'Field notes'), (12, 'A page about hedges'),
  (13, 'https://example.org/hedges'), (14, 'Thrown away'), (15, 'Circle Reader'), (16, 'https://example.org/moths/data');
INSERT INTO itemData VALUES
  (1, 1, 1), (1, 2, 2), (1, 4, 3), (1, 8, 4), (1, 6, 5),
  (6, 1, 6), (6, 2, 7), (6, 3, 8), (6, 7, 9), (6, 5, 10),
  (9, 5, 16),
  (14, 1, 11),
  (16, 1, 12), (16, 5, 13),
  (17, 1, 14),
  (19, 1, 15);
INSERT INTO creators VALUES (1, 'Rowan', 'Vale'), (2, 'Ines', 'Calder'), (3, 'Tomas', 'Reed'), (4, 'Ada', 'Finch');
INSERT INTO itemCreators VALUES (1, 1, 1, 0), (1, 4, 2, 1), (6, 2, 1, 0), (6, 3, 1, 1);
INSERT INTO tags VALUES (1, 'gardens'), (2, 'added by the publisher');
INSERT INTO itemTags VALUES (1, 1, 0), (1, 2, 1), (6, 1, 0);

INSERT INTO collections VALUES
  (1, 'Gardens', NULL, 1, 'COLL0001'),
  (2, 'Walls', 1, 1, 'COLL0002'),
  (3, 'Nothing yet', NULL, 1, 'COLL0003'),
  (4, 'Old sorting', NULL, 1, 'COLL0004'),
  (5, 'Shared', NULL, 2, 'COLLGRP1');
INSERT INTO deletedCollections VALUES (4);
INSERT INTO collectionItems (collectionID, itemID) VALUES (2, 1), (4, 1), (1, 6), (5, 19);

INSERT INTO itemAttachments (itemID, parentItemID, linkMode, contentType, path) VALUES
  (2, 1, 0, 'application/epub+zip', 'storage:garden.epub'),
  (3, 1, 0, 'application/pdf', 'storage:walled.pdf'),
  (4, 1, 1, 'text/html', 'storage:index.html'),
  (7, 6, 1, 'text/markdown', 'storage:moths.md'),
  (8, 16, 1, 'application/pdf', 'storage:hedges.pdf'),
  (9, 6, 3, NULL, NULL),
  (14, NULL, 2, 'text/markdown', '{LINKED}'),
  (18, 17, 0, 'application/pdf', 'storage:gone.pdf'),
  (20, 19, 0, 'text/plain', 'storage:reading list.txt');
INSERT INTO itemNotes VALUES
  (5, 1, '<div data-schema-version="8"><p>A <strong>slow</strong> book, see <a href="https://example.org/walls">walls</a>.</p><ul><li>the gate</li><li>the moths</li></ul></div>', 'A slow book'),
  (15, NULL, '<h1>Seeds to order</h1><p>Poppy, flax.</p>', 'Seeds to order');
INSERT INTO itemAnnotations (itemID, parentItemID, type, text, comment, pageLabel, sortIndex, position) VALUES
  (10, 2, 1, 'Water shone on the tips of the leaves.', 'Lovely.', '', '00000|00000050', '{"type":"FragmentSelector","conformsTo":"http://www.idpf.org/epub/linking/cfi/epub-cfi.html","value":"epubcfi(/6/2!/4/2,/1:31,/1:69)"}'),
  (11, 3, 1, 'reader', NULL, '1', '00000|000010|00100', '{"pageIndex":0,"rects":[[10,10,60,22]]}'),
  (12, 3, 1, 'words that are not on this page', 'From the scan.', '1', '00000|000020|00200', '{"pageIndex":0,"rects":[[10,40,60,52]]}'),
  (13, 3, 2, NULL, 'Remember the gate.', '1', '00000|000030|00300', '{"pageIndex":0,"rects":[[10,70,30,90]]}');
INSERT INTO itemRelations VALUES (6, 1, 'http://zotero.org/users/local/AbCdEfGh/items/BOOK0001'), (6, 1, 'http://zotero.org/groups/77/items/GROUPBK1'), (6, 2, 'http://zotero.org/groups/77/items/SAMEAS01');

-- The account the library syncs with, and the hash Zotero's servers hold for the file that was never downloaded.
INSERT INTO settings VALUES ('account', 'userID', 4242);
UPDATE itemAttachments SET storageHash = '1d6a8c9c76bd9ec70bee9d614084eee3' WHERE itemID = 8;

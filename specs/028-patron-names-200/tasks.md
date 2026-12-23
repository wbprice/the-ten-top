# Tasks: Patron Names to 200

- [ ] Task 1: `src/common/name_pool.rs` — Expand the name list in `NamePool::new()` to exactly 200 unique first names, half American / half international: keep the existing 24 (16 American, 8 international: 2 each Japanese/Arabic/Hebrew/Indian) and add 84 American + 92 international (15 more each Japanese/Arabic/Hebrew/Indian → 17 each, 16 Chinese, 16 Thai). | Verify: `cargo check` passes; count of `".to_string()` entries in the file is 200.
- [ ] Task 2: Manual acceptance — Run `cargo run`. Patrons and workers receive distinct names; no fallback "Patron N"/"Worker N" names appear during normal play. | Verify: manual.
- [ ] Task 3: `BACKLOG.md` — Check off "Scale up the number of patron names to 200". | Verify: `grep` shows the item checked.

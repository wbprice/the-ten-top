# Tasks: Patron Names to 200

- [x] Task 1: `src/common/name_pool.rs` — Expand the name list in `NamePool::new()` to exactly 200 unique first names: 75 American, 25 Hispanic, and 100 other international (17 each Japanese/Arabic/Hebrew/Indian, 16 Chinese, 16 Thai). All 24 original names kept, all 200 distinct. | Verify: `cargo check` passes; count of `".to_string()` entries in the file is 200.
- [ ] Task 2: Manual acceptance — Run `cargo run`. Patrons and workers receive distinct names; no fallback "Patron N"/"Worker N" names appear during normal play. | Verify: manual.
- [ ] Task 3: `BACKLOG.md` — Check off "Scale up the number of patron names to 200". | Verify: `grep` shows the item checked.

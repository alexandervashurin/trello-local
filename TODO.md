# 📝 TODO List

## 🔴 Critical (Immediate)
- [ ] **Fix Database Inconsistency**: The project is advertised as using SQLite, but the code is currently using PostgreSQL.
    - [ ] Update `backend/Cargo.toml` to use `sqlx` with `sqlite` features.
    - [ ] Refactor `backend/src/db.rs` to use `sqlx::SqlitePool`.
    - [ ] Rewrite SQL migrations in `db.rs` to be SQLite compatible:
        - [ ] Change `BIGSERIAL PRIMARY KEY` to `INTEGER PRIMARY KEY`.
        - [ ] Change `EXTRACT(EPOCH FROM NOW())::BIGINT` to `(strftime('%s', 'now'))`.
        - [ ] Change `DOUBLE PRECISION` to `REAL`.
        - [ ] Remove Postgres-specific `setval` calls.
    - [ ] Update `backend/src/main.rs` to correctly handle the database connection string for SQLite.

## 🟡 High (Next Steps)
- [ ] **Improve Test Coverage**: Add unit tests for controllers and models as suggested in `DEVELOPMENT_PLAN.md`.
- [ ] **Implement Priority 4 Optimizations**:
    - [ ] 4.1 Caching (Redis).
    - [ ] 4.2 Pagination for large boards.
    - [ ] 4.3 Database Index Optimization.
    - [ ] 4.4 Frontend Optimization (Code splitting, lazy loading).

## 🟢 Low (Maintenance)
- [ ] **Cleanup**: Ensure all `unwrap()` are replaced by `expect()` (though `DEVELOPMENT_PLAN.md` says this is completed, I should verify).
- [ ] **Documentation**: Update `README.md` if any deployment steps change.

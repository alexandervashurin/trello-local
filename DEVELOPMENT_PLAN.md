# 📋 План разработки Trello Local

**Дата создания:** 1 апреля 2026 г.  
**Статус:** Активный

---

## 📊 Анализ проекта

**Trello Local** — это локальный менеджер задач с архитектурой MVC на Rust (Axum + SQLite) + Yew (WASM) frontend.

### Текущий статус

| Компонент | Статус | Примечание |
|-----------|--------|------------|
| Backend (Rust) | ✅ Готово | Axum, SQLx, JWT, bcrypt |
| Frontend (Rust/Yew) | ✅ В процессе | Yew, Bootstrap-стили |
| База данных | ✅ Готово | SQLite с миграциями |
| Docker | ✅ Готово | docker-compose, healthcheck |
| Безопасность | ✅ 9.5/10 | Пройден аудит 27.02.2026 |

### Реализованный функционал

- ✅ Аутентификация (JWT + сессии, rate limiting, валидация паролей)
- ✅ CRUD досок, списков, карточек, комментариев, вложений
- ✅ Чек-листы, метки, исполнители
- ✅ Календарь, поиск, экспорт (JSON/CSV)
- ✅ Управление участниками и приглашения
- ✅ История активности

---

## 🎯 Направления развития

### Приоритет 1: Критические улучшения (1-2 недели)

| ID | Задача | Описание | Файлы | Статус |
|----|--------|----------|-------|--------|
| 1.1 | Замена `.unwrap()` на `.expect()` | 18 `unwrap()` в контроллерах → `expect()` с сообщениями | `controllers/*.rs` | ✅ Completed |
| 1.2 | Content Security Policy | Добавить CSP заголовки для XSS-защиты | `main.rs`, `middleware/` | ✅ Completed |
| 1.3 | Автоматизация cargo audit | CI/CD pipeline для проверки уязвимостей | `.github/workflows/` | ✅ Completed |
| 1.4 | Логирование событий безопасности | Аудит логинов, неудачных попыток входа | `controllers/auth.rs`, `users.rs` | ✅ Completed |

### Приоритет 2: Функциональные улучшения (2-4 недели)

| ID | Задача | Описание | Приоритет | Статус |
|----|--------|----------|-----------|--------|
| 2.1 | Уведомления | WebSocket/polling для уведомлений о изменениях | Высокий | ✅ Completed |
| 2.2 | История изменений карточек | Версионирование содержимого карточек | Высокий | ✅ Completed |
| 2.3 | Шаблоны досок | Сохранение/применение шаблонов | Средний | ✅ Completed |
| 2.4 | Массовые операции | Выделение нескольких карточек, перемещение | Средний | ✅ Completed |
| 2.5 | Тёмная тема | Переключатель темы на frontend | Низкий | ✅ Completed |

### Приоритет 3: Безопасность и production (1-2 месяца)

| ID | Задача | Описание | Статус |
|----|--------|----------|--------|
| 3.1 | HTTPS поддержка | Документация для reverse proxy (nginx/Caddy) | ✅ Completed |
| 3.2 | 2FA аутентификация | TOTP (Google Authenticator) | ✅ Completed |
| 3.3 | Гранулярные права | Детализированные разрешения (создание, редактирование, удаление) | ✅ Completed |
| 3.4 | OAuth2 провайдеры | Вход через GitHub, Google | ✅ Completed |
| 3.5 | Backup/restore API | Автоматическое резервное копирование | ✅ Completed |

### Приоритет 4: Оптимизация (постоянно)

| ID | Задача | Описание | Статус |
|----|--------|----------|--------|
| 4.1 | Кэширование | Redis для сессий, частых запросов | ⏳ Pending |
| 4.2 | Пагинация | Для больших досок (100+ карточек) | ⏳ Pending |
| 4.3 | Индексы БД | Оптимизация поисковых запросов | ⏳ Pending |
| 4.4 | Frontend оптимизация | Code splitting, lazy loading | ⏳ Pending |

---

## 📁 Структура работ по файлам

```
backend/src/
├── controllers/
│   ├── auth.rs          # Приоритет 1.4 ✅
│   ├── calendar.rs      # Готово ✅
│   ├── export.rs        # Готово ✅
│   ├── sessions.rs      # Готово ✅
│   ├── users.rs         # Приоритет 1.4 ✅
│   └── checklists.rs    # Готово ✅
├── middleware/
│   ├── auth.rs          # Готово ✅
│   ├── rate_limit.rs    # Готово ✅
│   └── security_headers.rs  # Приоритет 1.2 ✅
└── main.rs              # Приоритет 1.2 ✅

.github/workflows/
└── rust.yml             # Приоритет 1.3 ✅

frontend/
├── src/
│   ├── components/
│   │   ├── app.rs
│   │   ├── login.rs
│   │   └── boards.rs
│   ├── services/
│   │   ├── api.rs
│   │   └── auth.rs
├── static/css/
│   └── ... (copy all CSS files)
├── index.html
└── dist/  (WASM + JS bundle)
```

---

## 🚀 Быстрый старт для разработки

### 1. Клонирование и запуск

```bash
# Клонирование репозитория
git clone https://github.com/alexandervashurin/trello-local.git
cd trello-local

# Запуск через Docker
docker-compose up -d

# Просмотр логов
docker-compose logs -f
```

### 2. Разработка backend

```bash
cd backend

# Сборка
cargo build --release

# Запуск
cargo run

# Тесты
cargo test

# Проверка кода
cargo clippy --all-targets
cargo audit
```

### 3. Frontend

```bash
# Frontend обслуживается статически из папки frontend/dist/
# Откройте в браузере: http://localhost:8080
```

### 4. Переменные окружения

```bash
# .env файл (для разработки)
JWT_SECRET=your-secret-key-here
DATABASE_PATH=./data/trello.db
RUST_LOG=info
FRONTEND_DIR=./frontend/dist
```

---

## 📈 Метрики успеха

| Метрика | Текущее значение | Цель | Статус |
|---------|------------------|------|--------|
| cargo audit уязвимости | 1 (не влияет) | 0 | ⚠️ |
| unwrap() в коде | 0 | 0 | ✅ |
| clippy warnings | 0 | 0 | ✅ |
| Покрытие тестами | 8 интеграционных | + unit тесты | ⚠️ |
| Security score | 9.5/10 | 10/10 | ⚠️ |
| Время сборки Docker | ~5 мин | <3 мин | ⏳ |
| Размер образа Docker | ~150 MB | <100 MB | ⏳ |

---

## 🧪 Тестирование

### Запуск тестов

```bash
cd backend
cargo test
```

### Интеграционные тесты (8 шт.)

- `test_create_board` — создание доски
- `test_get_boards` — получение списка досок
- `test_create_list` — создание списка
- `test_create_card` — создание карточки
- `test_auth_register` — регистрация пользователя
- `test_auth_login` — вход пользователя
- `test_search_boards` — поиск досок
- `test_comments` — комментарии к карточкам

### Проверка безопасности

```bash
# Аудит уязвимостей
cargo audit

# Статический анализ
cargo clippy --all-targets -- -D warnings

# Проверка форматирования
cargo fmt --check
```

---

## 📝 История изменений плана

| Дата | Изменение | Автор |
|------|-----------|-------|
| 2026-04-01 | Первоначальное создание плана | — |
| 2026-04-01 | Задача 1.1: Замена `.unwrap()` на `.expect()` (18 замен), исправление clippy warnings | ✅ Completed |
| 2026-04-01 | Задачи 1.2, 1.3: CSP заголовки, CI/CD для cargo audit | ✅ Completed |
| 2026-04-01 | Задача 1.4: Логирование событий безопасности (аудит логинов) | ✅ Completed |
| 2026-04-01 | **Приоритет 1 завершён полностью** | 🎉 |
| 2026-04-01 | Задача 3.2: 2FA аутентификация (TOTP) — backend (auth.rs, models, БД) + frontend (login.html, app.js) | ✅ Completed |
| 2026-04-01 | Декомпозиция frontend/app.js (2659 строк) на 21 ES6 модуль по 50-150 строк | ✅ Completed |
| 2026-04-01 | Задача 3.3: Гранулярные права доступа — backend (permissions.rs, БД) + frontend (permissions.js) | ✅ Completed |
| 2026-04-01 | Задача 3.4: OAuth2 провайдеры — backend (oauth.rs, БД) + frontend (login.html) | ✅ Completed |
| 2026-04-01 | Декомпозиция style.css (1606 строк) на 16 CSS модулей | ✅ Completed |
| 2026-04-01 | Задача 3.5: Backup/restore API — backend (backup.rs, БД) + frontend (backup.js, backup.css) | ✅ Completed |

---

## 🔗 Ссылки

- [README.md](README.md) — основная документация
- [SECURITY_AUDIT_2026.md](SECURITY_AUDIT_2026.md) — аудит безопасности
- [SECURITY_FIXES.md](SECURITY_FIXES.md) — исправления уязвимостей
- [GitHub репозиторий](https://github.com/alexandervashurin/trello-local)

---

## 📞 Контакты

По вопросам разработки: alexandervashurin@yandex.ru

---

**Последнее обновление:** 1 апреля 2026 г.

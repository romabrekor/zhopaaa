# sales-system
1. Установить Rust (rustup.rs).
2. `cp .env.example .env`, заполнить.
3. `cargo test && cargo run`
4. Парсер шлёт POST на http://127.0.0.1:8000/ingest с заголовком X-Ingest-Secret.

Сообщения клиентам система не отправляет: после /approve владелец отправляет текст вручную.

## Деплой на Bothost
1. Git URL: https://github.com/romabrekor/zhopaaa
2. Включить «свой Dockerfile».
3. Переменные: INGEST_SECRET, TELEGRAM_BOT_TOKEN, OWNER_CHAT_ID, OPENROUTER_API_KEY, OPENROUTER_MODEL=openrouter/free.
   PORT задаёт хостинг; BIND_ADDR и DATABASE_URL не нужны.
4. База: /app/data/sales.db. Всё вне /app/data стирается при редеплое.
5. Остановите другие копии бота с тем же токеном.

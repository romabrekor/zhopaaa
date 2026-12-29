# sales-system
1. Установить Rust (rustup.rs).
2. `cp .env.example .env`, заполнить.
3. `cargo test && cargo run`
4. Парсер шлёт POST на http://127.0.0.1:8000/ingest с заголовком X-Ingest-Secret.

Сообщения клиентам система не отправляет: после /approve владелец отправляет текст вручную.

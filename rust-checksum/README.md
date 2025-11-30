# 🦀 rust-checksum

Быстрая CLI утилита для расчёта контрольных сумм и хэшей файлов на **Rust**.

## 🚀 Установка

```bash
cd rust-checksum
cargo build --release
```

Исполняемый файл будет в `target/release/rust-checksum` (или `rust-checksum.exe` на Windows).

## 📖 Использование

### Основные примеры

```bash
# SHA256 (по умолчанию)
./rust-checksum file.txt

# Указать алгоритм
./rust-checksum -a md5 file.txt
./rust-checksum --algo sha1 file.txt

# Несколько файлов
./rust-checksum -a crc32 file1.txt file2.txt file3.txt

# Чтение из stdin
echo "Hello, World!" | ./rust-checksum -a sha256

# Список доступных алгоритмов
./rust-checksum --list

# Версия
./rust-checksum --version
```

## 🔐 Поддерживаемые алгоритмы

| Алгоритм | Ключ    | Описание                  | Crate           |
|----------|---------|---------------------------|-----------------|
| CRC32    | `crc32` | Контрольная сумма IEEE    | `crc32fast`     |
| MD5      | `md5`   | MD5 хэш (устаревший)      | `md-5`          |
| SHA-1    | `sha1`  | SHA-1 хэш (устаревший)    | `sha1`          |
| SHA-256  | `sha256`| SHA-256 (по умолчанию)    | `sha2`          |
| SHA-512  | `sha512`| SHA-512                   | `sha2`          |

## 💡 Примеры из реальной жизни

```bash
# Проверить целостность скачанного файла
./rust-checksum -a sha256 ubuntu-22.04.iso
# Сравнить с эталонной суммой

# Быстрая проверка через CRC32
./rust-checksum -a crc32 *.zip

# Генерация хэша для пароля (stdin)
echo -n "MyPassword123" | ./rust-checksum -a sha512
```

## 🎯 Совместимость

Вывод совместим с стандартными утилитами:
- `md5sum`
- `sha1sum`
- `sha256sum`
- `sha512sum`

Формат: `<hash>  <filename>`

## ⚡ Производительность

Использует проверенные crates из экосистемы **RustCrypto** — максимальная производительность и безопасность!

- `crc32fast` — оптимизированный CRC32
- `md-5`, `sha1`, `sha2` — криптографические хэши
- Zero-cost abstractions

## 📦 Зависимости

Все зависимости объявлены в `Cargo.toml`:
- `clap` — парсинг CLI аргументов
- `crc32fast` — CRC32
- `md-5`, `sha1`, `sha2` — хэш-функции (RustCrypto)
- `hex` — форматирование вывода

## 📝 Лицензия

MIT


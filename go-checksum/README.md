# 🦫 go-checksum

Быстрая CLI утилита для расчёта контрольных сумм и хэшей файлов на **Go**.

## 🚀 Установка

```bash
cd go-checksum
go build -o go-checksum
```

## 📖 Использование

### Основные примеры

```bash
# SHA256 (по умолчанию)
./go-checksum file.txt

# Указать алгоритм
./go-checksum -a md5 file.txt
./go-checksum --algo sha1 file.txt

# Несколько файлов
./go-checksum -a crc32 file1.txt file2.txt file3.txt

# Чтение из stdin
echo "Hello, World!" | ./go-checksum -a sha256

# Список доступных алгоритмов
./go-checksum --list

# Версия
./go-checksum --version
```

## 🔐 Поддерживаемые алгоритмы

| Алгоритм | Ключ    | Описание                  |
|----------|---------|---------------------------|
| CRC32    | `crc32` | Контрольная сумма IEEE    |
| MD5      | `md5`   | MD5 хэш (устаревший)      |
| SHA-1    | `sha1`  | SHA-1 хэш (устаревший)    |
| SHA-256  | `sha256`| SHA-256 (по умолчанию)    |
| SHA-512  | `sha512`| SHA-512                   |

## 💡 Примеры из реальной жизни

```bash
# Проверить целостность скачанного файла
./go-checksum -a sha256 ubuntu-22.04.iso
# Сравнить с эталонной суммой

# Быстрая проверка через CRC32
./go-checksum -a crc32 *.zip

# Генерация хэша для пароля (stdin)
echo -n "MyPassword123" | ./go-checksum -a sha512
```

## 🎯 Совместимость

Вывод совместим с стандартными утилитами:
- `md5sum`
- `sha1sum`
- `sha256sum`
- `sha512sum`

Формат: `<hash>  <filename>`

## ⚡ Производительность

Использует стандартную библиотеку Go (`crypto/*`, `hash/*`) — очень быстро и без зависимостей!

## 📝 Лицензия

MIT


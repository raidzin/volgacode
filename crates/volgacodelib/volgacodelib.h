#include <stdarg.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdlib.h>

/**
 * Результат создания кода
 *
 * Возвращается функцией [`generate`]. Чтобы получить поля структуры используются методы:
 * - [`get_len`] - Получить размер ответа
 * - [`write_to_buf`] - Записать данные в буфер
 * - [`get_error`] - Получить текст ошибки (если она есть)
 * - [`free`] - Освободить память выделенную для [Code]
 *
 * <div class="warning">
 *
 * ### Важно!
 * После использования [`Code`] нужно чистить память используя [`free(code)`][free]
 *
 * </div>
 */
typedef struct Code {
  uint32_t len;
  unsigned char *data_ptr;
  char *err;
} Code;

/**
 * Генерирует PNG изображение штрих-кода
 *
 * Все строки должны быть **utf-8** и заканчиваться нуль байтом `\0`
 *
 * ## Параметры
 * - `data` - Указатель на строку с данными
 * - `code_type` - Указатель на строку с типом кода. Варианты есть в [CodeType]
 * - `size` - Размер кода в пикселях
 */
struct Code *generate(const char *data,
                      const char *code_type,
                      unsigned int size);

/**
 * Получить размер ответа
 *
 * ## Параметры
 * - `code` - Указатель на [Code]
 */
uint32_t get_len(const struct Code *code);

/**
 * Записать данные в буфер
 *
 * ## Параметры
 * - `code` - Указатель на [Code]
 * - `buf` - Указатель на выходной буфер
 *
 * Размер `buf` должен быть не меньше чем длина из функции [`get_len`]
 */
void write_to_buf(const struct Code *code,
                  unsigned char *buf);

/**
 * Получить текст ошибки (если она есть)
 *
 * ## Параметры
 * - `code` - Указатель на [Code]
 * - `string` - Указатель на выходную строку
 */
void get_error(const struct Code *code, char *string);

/**
 * Освободить память выделенную для [Code]
 *
 * ## Параметры
 * - `code` - Указатель на [Code]
 */
void free(struct Code *code);

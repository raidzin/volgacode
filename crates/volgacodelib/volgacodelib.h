#include <stdarg.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdlib.h>

/**
 * Результат создания кода
 *
 * Возвращается функцией [`generate`][crate::generate]. Чтобы получить поля структуры используются методы:
 * - [`get_len`][crate::get_len] - Получить длину ответа
 * - [`write_to_buf`][crate::write_to_buf] - Записать данные в буфер
 * - [`get_err_len`][crate::get_err_len] - Получить длину ошибки
 * - [`write_err_to_buf`][crate::write_err_to_buf] - Получить текст ошибки (если она есть)
 * - [`free`][crate::free] - Освободить память выделенную для [Code]
 *
 * <div class="warning">
 *
 * ### Важно!
 * После использования [`Code`] нужно чистить память используя [`free(code)`][crate::free]
 *
 * </div>
 */
typedef struct Code {
  uint32_t data_len;
  uint32_t err_len;
  const unsigned char *data;
  const char *err;
} Code;

/**
 * Генерирует JPEG изображение штрих-кода - [Code]
 *
 * Все строки должны быть **utf-8** и заканчиваться нуль байтом `\0`
 *
 * # Параметры
 * - `data` - Указатель на строку с данными
 * - `code_type` - Указатель на строку с типом кода. Варианты есть в [CodeType][volgacode::CodeType]
 * - `size` - Размер кода в пикселях
 *
 * # Примеры
 *
 * ```rust
 * # use volgacodelib::{free, generate};
 *
 * let code = unsafe { generate(c"123456".as_ptr(), c"itf".as_ptr(), 0) };
 *
 * unsafe { free(code) }
 * ```
 * # Safety
 *
 * Данные и тип кода обязательно должны кончаться '\0' байтом
 */
const struct Code *generate(const char *data,
                            const char *code_type,
                            uint32_t size);

/**
 * Получить количество байтов в изображении
 *
 * # Параметры
 * - `code` - Указатель на [Code]
 *
 * # Примеры
 *
 * ```rust
 * # use std::ptr;
 * # use volgacodelib::{Code, free, generate, get_len};
 *
 * let code = unsafe { generate(c"123456".as_ptr(), c"itf".as_ptr(), 0) };
 *
 * unsafe {
 *     assert_eq!(get_len(code as *const Code), 1517);
 *     assert_eq!(get_len(ptr::null()), 0);
 * }
 *
 * # unsafe { free(code) }
 * ```
 * # Safety
 *
 * Указатель обязан быть на структуру [Code]
 */
uint32_t get_len(const struct Code *code);

/**
 * Записать данные` в буфер
 *
 * # Параметры
 * - `code` - Указатель на [Code]
 * - `buf` - Указатель на выходной буфер
 *
 * # Safety
 *
 * - Указатель обязан быть на структуру [Code]
 * - Размер `buf` должен быть не меньше чем длина из функции [`get_len`]
 */
void write_to_buf(const struct Code *code,
                  unsigned char *buf);

/**
 * Получить количество байтов в ошибке
 *
 * # Параметры
 * - `code` - Указатель на [Code]
 *
 * # Safety
 * Указатель обязан быть на структуру [Code]
 */
uint32_t get_err_len(const struct Code *code);

/**
 * Получить текст ошибки (если она есть)
 *
 * # Параметры
 * - `code` - Указатель на [Code]
 * - `string` - Указатель на выходную строку
 *
 * # Safety
 *
 * - Указатель обязан быть на структуру [Code]
 * - Размер `str_buf` должен быть не меньше чем длина из функции [`get_err_len`]
 */
void write_err_to_buf(const struct Code *code,
                      char *str_buf);

/**
 * Освободить память выделенную для [Code]
 *
 * # Параметры
 * - `code` - Указатель на [Code]
 *
 * # Safety
 * Указатель обязан быть на структуру [Code]
 */
void free(const struct Code *code);

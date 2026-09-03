#include <stdarg.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdlib.h>

/**
 * Результат создания кода
 *
 * Возвращается функцией [`generate`][crate::generate]. Чтобы получить поля структуры используются методы:
 * - [`get_len`][crate::get_len] - Получить размер ответа
 * - [`write_to_buf`][crate::write_to_buf] - Записать данные в буфер
 * - [`get_error`][crate::get_error] - Получить текст ошибки (если она есть)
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
  uint32_t len;
  unsigned char *data_ptr;
  char *err;
} Code;

/**
 * Генерирует JPEG изображение штрих-кода - [Code]
 *
 * Все строки должны быть **utf-8** и заканчиваться нуль байтом `\0`
 *
 * ## Параметры
 * - `data` - Указатель на строку с данными
 * - `code_type` - Указатель на строку с типом кода. Варианты есть в [CodeType][volgacode::CodeType]
 * - `size` - Размер кода в пикселях
 *
 * # Примеры
 *
 * ```rust
 * use volgacodelib::generate;
 *
 * let code = unsafe { generate(c"123456".as_ptr(), c"itf".as_ptr(), 0) };
 * ```
 */
struct Code *generate(const char *data,
                      const char *code_type,
                      unsigned int size);

/**
 * Получить количество байтов в изображении
 *
 * ## Параметры
 * - `code` - Указатель на [Code]
 *
 * # Примеры
 *
 * ```rust
 * # use std::ptr;
 * # use std::ffi::c_char;
 * # use volgacodelib::{Code, get_len, generate};
 *
 * let code = unsafe { generate(c"123456".as_ptr(), c"itf".as_ptr(), 0) };
 *
 * unsafe {
 *     assert_eq!(get_len(code as *const Code), 1517);
 *     assert_eq!(get_len(ptr::null()), 0);
 * }
 * ```
 */
uint32_t get_len(const struct Code *code);

/**
 * Записать данные` в буфер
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

DECLARE
   code_data VARCHAR2(1000);
   code_type VARCHAR2(1000);
   code_ptr ORA_FFI.POINTERTYPE;
   code_size  PLS_INTEGER;
   raw_buf RAW(100000);
   err_text VARCHAR2(1000);
BEGIN
   -- Получаем указатель на сгенерированный код
   code_ptr := generate_code(code_data, code_type, 0);

   -- 1. Получить длину
   code_size := get_code_len(code_ptr);

   -- 2. Получить данные (передаём буфер)
   get_code_data(code_ptr, raw_buf);

   -- 3. Получить текст ошибки
   get_code_err(code_ptr, err_text);

   -- Используем полученные значения...
   -- ...

   -- 4. Освободить память в конце !!!
   free_code(code_ptr);
END;

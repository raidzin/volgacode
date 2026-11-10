-- Инициализация библиотеки если не было
-- В триггере `WHEN-NEW-FORM-INSTANCE` нужно написать следующий код:
IF NOT ORA_FFI.is_loaded('volgacodelib') THEN
   ORA_FFI.load_library('C:\TMP\volgacode\volgacodelib\', 'volgacodelib.dll');
END IF;

FUNCTION generate_code() RETURN ORA_FFI.POINTERTYPE;
PRAGMA INTERFACE(C, generate, "generate", CDECL);

FUNCTION get_code_len(ptr ORA_FFI.POINTERTYPE) RETURN PLS_INTEGER;
PRAGMA INTERFACE(C, get_size, "get_len", CDECL);

PROCEDURE get_code_data(ptr ORA_FFI.POINTERTYPE, out_buf OUT RAW);
PRAGMA INTERFACE(C, get_code_data, "write_to_buf", CDECL);

FUNCTION get_err_len(ptr ORA_FFI.POINTERTYPE) RETURN PLS_INTEGER;
PRAGMA INTERFACE(C, get_err_len, "get_err_len", CDECL);

PROCEDURE get_code_err(ptr ORA_FFI.POINTERTYPE, err_text OUT VARCHAR2);
PRAGMA INTERFACE(C, get_code_err, "write_err_to_buf", CDECL);

PROCEDURE free_code(ptr ORA_FFI.POINTERTYPE);
PRAGMA INTERFACE(C, free_code, "free", CDECL);

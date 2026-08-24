CREATE OR REPLACE LIBRARY volgacode AS 'volgacodelib_ora.dll';

CREATE OR REPLACE PROCEDURE generate_code(
    code_data IN VARCHAR2,
    code_type IN VARCHAR2,
    code_size IN POSITIVE,
    generated_code IN OUT BLOB
)
AS LANGUAGE C
LIBRARY volgacode
NAME "generate_code"
WITH CONTEXT
PARAMETERS (
    CONTEXT,
    code_data STRING,
    code_data INDICATOR short,
    code_type STRING,
    code_type INDICATOR short,
    code_size UNSIGNED int,
    generated_code OCILOBLOCATOR
);

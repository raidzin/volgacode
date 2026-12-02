import ctypes
from collections.abc import Generator
from contextlib import contextmanager
from pathlib import Path

_LIB: ctypes.CDLL | None = None
type CodePtr = ctypes._Pointer[Code]


def generate(data: str, type: str, size: int = 0) -> CodePtr:
    return _lib().generate(
        data.encode("utf-8"),
        type.encode("utf-8"),
        size,
    )


def get_len(code_ptr: CodePtr) -> int:
    return _lib().get_len(code_ptr)


def get_err_len(code_ptr: CodePtr) -> int:
    return _lib().get_err_len(code_ptr)


def write_to_buf(code_ptr: CodePtr, out_buffer: bytearray):
    buff = (ctypes.c_ubyte * len(out_buffer)).from_buffer(out_buffer)
    _lib().write_to_buf(code_ptr, buff)


def write_err_to_buf(code_ptr: CodePtr, out_buffer: bytearray):
    _lib().write_err_to_buf(code_ptr, out_buffer)


def free(code_ptr: CodePtr) -> None:
    _lib().free(code_ptr)


@contextmanager
def code(data: str, type: str, size: int = 0) -> Generator[Code]:

    code_ptr = _lib().generate(
        data.encode("utf-8"),
        type.encode("utf-8"),
        size,
    )

    try:
        yield code_ptr.contents
    finally:
        free(code_ptr)


class Code(ctypes.Structure):
    _fields_ = [
        ("data_len", ctypes.c_uint32),
        ("err_len", ctypes.c_uint32),
        ("data", ctypes.POINTER(ctypes.c_ubyte)),
        ("err", ctypes.c_char_p),
    ]

    def get_content(self) -> bytes:
        return ctypes.memoryview_at(
            self.data,
            self.data_len,
            readonly=True,
        ).tobytes()

    def get_err(self) -> str | None:
        if self.err_len == 0:
            return None
        return ctypes.string_at(self.err, self.err_len).decode("utf-8")

    def __len__(self) -> int:
        return self.data_len


def _lib() -> ctypes.CDLL:
    if _LIB is None:
        raise RuntimeError("DLL not loaded")
    return _LIB


def load_dll(lib_path: str | Path) -> None:
    global _LIB

    if _LIB is not None:
        return

    _code_p = ctypes.POINTER(Code)

    _LIB = ctypes.CDLL(lib_path)
    _LIB.generate.argtypes = [
        ctypes.c_char_p,
        ctypes.c_char_p,
        ctypes.c_uint32,
    ]
    _LIB.generate.restype = _code_p

    _LIB.get_len.argtypes = [_code_p]
    _LIB.get_len.restype = ctypes.c_uint32

    _LIB.get_err_len.argtypes = [_code_p]
    _LIB.get_err_len.restype = ctypes.c_uint32

    _LIB.write_to_buf.argtypes = [_code_p, ctypes.POINTER(ctypes.c_ubyte)]
    _LIB.write_to_buf.restype = None

    _LIB.write_err_to_buf.argtypes = [_code_p, ctypes.c_char_p]
    _LIB.write_err_to_buf.restype = None

    _LIB.free.argtypes = [_code_p]
    _LIB.free.restype = None

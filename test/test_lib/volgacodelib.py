import ctypes
from collections.abc import Generator
from contextlib import contextmanager
from dataclasses import dataclass
from pathlib import Path

_LIB: ctypes.CDLL | None = None


@dataclass
class Code:
    _lib: ctypes.CDLL
    _ptr: ctypes.c_void_p

    def __len__(self) -> int:
        return self._lib.get_len(self._ptr)

    def data(self) -> bytes | None:
        data_len = self._lib.get_len(self._ptr)

        if data_len == 0:
            return None
        buf = ctypes.create_string_buffer(data_len)
        self._lib.write_to_buf(self._ptr, buf)

        return buf.raw

    def error(self) -> str | None:
        buf = ctypes.create_string_buffer(1000)
        self._lib.write_err_to_buf(self._ptr, buf)

        return None if len(buf.value) == 0 else buf.raw.decode("utf-8")

    def __del__(self) -> None:
        self._lib.free(self._ptr)


@contextmanager
def generate(data: str, type: str, size=0) -> Generator[Code]:
    if _LIB is None:
        raise RuntimeError

    code_ptr = _LIB.generate(
        data.encode("utf-8"),
        type.encode("utf-8"),
        size,
    )

    code = Code(_LIB, code_ptr)

    try:
        yield code
    finally:
        del code


def load_dll(path: Path) -> None:
    global _LIB

    if _LIB is not None:
        return

    _LIB = ctypes.CDLL(path)
    _LIB.generate.argtypes = [
        ctypes.c_char_p,
        ctypes.c_char_p,
        ctypes.c_uint32,
    ]
    _LIB.generate.restype = ctypes.c_void_p

    _LIB.get_len.argtypes = [ctypes.c_void_p]
    _LIB.get_len.restype = ctypes.c_uint32

    _LIB.write_to_buf.argtypes = [ctypes.c_void_p, ctypes.c_char_p]
    _LIB.write_to_buf.restype = None

    _LIB.write_err_to_buf.argtypes = [ctypes.c_void_p, ctypes.c_char_p]
    _LIB.write_err_to_buf.restype = None

    _LIB.free.argtypes = [ctypes.c_void_p]
    _LIB.free.restype = None

import ctypes
import random
from pathlib import Path


class CodeResponse(ctypes.Structure):
    _fields_ = [
        ('len', ctypes.c_uint32),
        ('data_ptr', ctypes.POINTER(ctypes.c_byte)),
        ('err', ctypes.POINTER(ctypes.c_char)),
    ]

    def parse(self) -> bytes:
        return (
            ctypes
            .memoryview_at(self.data_ptr, self.len, readonly=True)
            .tobytes()
        )



TARGET_DIR = Path(__file__) / '..' / '..' / '..' / 'target'
DEBUG_TARGET = TARGET_DIR / 'debug' / 'volgacodelib.dll'
RELEASE_TARGET = TARGET_DIR / 'release' / 'volgacodelib.dll'

dll = ctypes.CDLL(DEBUG_TARGET)
dll.generate_code.argtypes = [ctypes.c_char_p, ctypes.c_char_p, ctypes.POINTER(ctypes.c_uint32)]
dll.generate_code.restype = ctypes.POINTER(CodeResponse)


def generate_code(data: str, type: str, size: int | None = None) -> bytes:
    data_bytes = data.encode('utf-8')
    type_bytes = type.encode('utf-8')
    if size is None:
        size_ptr = ctypes.POINTER(ctypes.c_uint32)()
    else:
        size_ptr = ctypes.POINTER(ctypes.c_uint32)(ctypes.c_uint32(size))

    code_response = dll.generate_code(data_bytes, type_bytes, size_ptr)

    barcode_bytes = code_response.contents.parse()

    dll.free_code(code_response)

    return barcode_bytes


def main():
    data = "".join(random.choices("1234567890", k=14))
    response = generate_code(data, 'itf', 500)

    Path('demo.png').write_bytes(response)

if __name__ == "__main__":
    main()

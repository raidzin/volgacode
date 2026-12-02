from pathlib import Path

TARGET_DIR = Path(__file__) / ".." / ".." / ".." / "target"
DEBUG_TARGET = TARGET_DIR / "debug" / "volgacodelib.dll"
RELEASE_TARGET = TARGET_DIR / "release" / "volgacodelib.dll"


def main():
    import volgacodelib

    volgacodelib.load_dll(RELEASE_TARGET)

    code = volgacodelib.generate("123d4", "code128b")

    data_len = volgacodelib.get_len(code)
    print(f"{data_len=}")
    data = bytearray(data_len)
    volgacodelib.write_to_buf(code, data)

    with open("ttt.jpg", "wb") as file:
        file.write(data)


if __name__ == "__main__":
    main()

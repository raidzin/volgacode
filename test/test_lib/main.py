from pathlib import Path

TARGET_DIR = Path(__file__) / ".." / ".." / ".." / "target"
DEBUG_TARGET = TARGET_DIR / "debug" / "volgacodelib.dll"
RELEASE_TARGET = TARGET_DIR / "release" / "volgacodelib.dll"


def main():
    from volgacodelib import generate, load_dll

    load_dll(DEBUG_TARGET)

    with generate("1234", "itf") as code:
        print(code.error())
        data = code.data()

    if data is not None:
        Path("image.jpg").write_bytes(data)


if __name__ == "__main__":
    main()

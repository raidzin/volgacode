import functools
import re
import shutil
import subprocess
import sys
from enum import IntEnum
from pathlib import Path
from re import MULTILINE, UNICODE
from typing import Never

ENCODING = "utf-8"

RELEASE_PATH = Path() / "target" / "release"
CLI_PATH = RELEASE_PATH / "volgacode_cli.exe"

CHECK_STATUS_COMMAND = "git", "status"
HASH_COMMAND = "git", "rev-parse", "--short", "HEAD"
VERSION_COMMAND = "cargo", "info", "volgacode_cli"
TEST_COMMAND = "cargo", "test", "--package", "volgacode", "--package", "volgacode_cli"
BUILD_COMMAND = "cargo", "build", "--package", "volgacode_cli", "--color", "always"

ARCHIVE_FORMAT = "zip"

eprint = functools.partial(print, file=sys.stderr)
run_subprocess = functools.partial(
    subprocess.run,
    check=False,
    capture_output=True,
    encoding=ENCODING,
)


def main():
    version = get_version()
    commit_hash = get_commit_hash()
    semver = f"{version}+{commit_hash}"

    print(f"Testing volgacode and volgacode_cli v{version} ...")
    test()

    print("Tests success. Building...")
    build()

    print("Build success. Creating archive...")
    make_archive(semver)

    print("DONE")

    open_folder()


def get_version() -> str:
    version_result = run_subprocess(VERSION_COMMAND)

    if version_result.returncode != 0:
        eprint(version_result.stderr)
        eprint(version_result.stdout)
        eprint("Cant get version")
        exit(ExitReason.cant_get_version)

    pattern = re.compile(
        pattern=r"^version: (?P<version>\d\.\d\.\d[0-9a-zA-Z\._-]*)",
        flags=MULTILINE | UNICODE,
    )

    matches = re.search(pattern, version_result.stdout)

    if matches is None:
        eprint(version_result.stdout)
        eprint("Cant find version in ^^^^")
        exit(ExitReason.cant_find_version)

    return matches.groupdict()["version"]


def get_commit_hash() -> str:
    check_git_status()

    hash_result = run_subprocess(HASH_COMMAND)

    if hash_result.returncode != 0:
        eprint("Cant get commit hash")
        exit(ExitReason.cant_get_hash)

    return hash_result.stdout.strip()


def check_git_status():
    status_result = run_subprocess(CHECK_STATUS_COMMAND)

    if status_result.returncode != 0:
        eprint("Cant check git status")
        exit(ExitReason.check_status)

    if "nothing to commit" not in status_result.stdout:
        eprint("Has uncommited changes")
        exit(ExitReason.has_changes)


def test():
    test_result = run_subprocess(TEST_COMMAND)

    if test_result.returncode != 0:
        eprint(test_result.stderr)
        eprint(test_result.stdout)
        eprint("Tests faild")
        exit(ExitReason.test_faild)


def build():
    build_result = run_subprocess(BUILD_COMMAND)

    if build_result.returncode != 0:
        eprint(build_result.stderr)
        eprint(build_result.stdout)
        eprint("Build faild")
        exit(ExitReason.build_faild)


def make_archive(semver: str):
    program_name = f"volgacode-{semver}"
    archive_name = f"{program_name}.{ARCHIVE_FORMAT}"

    version_dir = RELEASE_PATH / program_name
    version_zip = RELEASE_PATH / archive_name

    if version_dir.is_file():
        eprint(f"Output {version_dir} is a file")
        exit(ExitReason.output_dir_is_file)

    if version_dir.exists():
        print("Found old folder, deleting")
        shutil.rmtree(version_dir)

    version_dir.mkdir()

    if version_zip.is_file():
        print("Found old archive, deleting")
        version_zip.unlink()

    shutil.copy(CLI_PATH, version_dir)
    shutil.make_archive(
        base_name=program_name,
        format=ARCHIVE_FORMAT,
        root_dir=version_dir,
    )

    shutil.move(archive_name, RELEASE_PATH)


def open_folder():
    run_subprocess(("explorer", RELEASE_PATH))


class ExitReason(IntEnum):
    check_status = 1
    has_changes = 2
    cant_get_version = 3
    cant_find_version = 4
    cant_get_hash = 5
    output_dir_is_file = 7
    build_faild = 7
    test_faild = 8


def exit(reason: ExitReason) -> Never:
    sys.exit(reason)


if __name__ == "__main__":
    main()

# Volgacode

библиотека и CLI инструмент для генерации штрих-кодов

## Сборка из исходников 

Для сборки проекта из исходного кода нужно

- Компилятор `rustc` его можно поставить используя [rustup](https://rustup.rs/)
- Инструмент сборки `cargo` _(Так же устанавливается инструментами **rustup**)_

> [!note]
> Для _AIX_ скачать инструменты rust можно на сайте [IBM](https://www.ibm.com/products/open-sdk-for-rust-aix)

В проекте есть несколько пакетов для сборки

- **volgacode_cli** - Консольная утилита для генерации штрих кодов
- **volgacodelib** - Подключаемая `C` библиотека
- **volgacodelib_ora** - Подключаемая `C` библиотека с поддержкой `WITH CONTEXT` oracle

После сборки выходные файлы будут находиться в папке _./target/release/<имя пакета>_

### Сборка консольной утилиты

```sh
cargo build --release --package volgacode_cli
```

### Сборка `C` библиотеки

```sh
cargo build --release --package volgacodelib
```

### Сборки `C` библиотеки с поддержкой oracle

Для сборки этого пакета потребуются дополнительные зависимости

- [**Oracle SDK**](https://www.oracle.com/database/technologies/instant-client/downloads.html) - для линковки c oracle
- [**Clang**](https://clang.llvm.org) - Компилятор `C`. Нужен при генерации новых биндингов (они уже есть в исходниках)

> [!note]
> Для сборки библиотеки с поддержкой oci нужно указать путь до папки с **oci sdk** используя переменную окружения `OCI_SDK_PATH`
>
> - Пример `OCI_SDK_PATH`  _./instantclient/sdk/lib/msvc_

Обычная сборка библиотеки:

```sh
cargo build --release --package volgacodelib_ora
```

Сборка с использованием аллокатора из OCI - [OCIExtProcAllocCallMemory](https://docs.oracle.com/en/database/oracle/oracle-database/23/adfns/external-procedures.html#GUID-A6A621A2-D82F-49E9-929D-2E93D9C04429) 

```sh
cargo build --release --package volgacodelib_ora --features ora-alloc
```

> [!note]
> Для сборки с генерацией биндингов нужно указать путь до папки с **clang** используя переменную окружения `LIBCLANG_PATH` и путь до подключаемой папки **instantclient** `INSTANTCLIENT_PATH`
>
> - Пример `LIBCLANG_PATH`  _./clang/bin_
> - Пример `INSTANTCLIENT_PATH`  _./instantclient/sdk/include_

Сборка с генерацией новых биндингов:

```sh
cargo build --release --package volgacodelib_ora --features ora-bind
```

Сборка с генерацией новых биндингов и использованием аллокатора:

```sh
cargo build --release --package volgacodelib_ora --features ora-bind,ora-alloc
```

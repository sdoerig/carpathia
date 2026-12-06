![Test Status](https://github.com/sdoerig/carpathia/actions/workflows/test.yml/badge.svg)
[![codecov](https://codecov.io/github/sdoerig/carpathia/graph/badge.svg?token=1OY5DTEXYB)](https://codecov.io/github/sdoerig/carpathia)

# carpathia-cli — Generate Code from PostgreSQL and MariaDB Schemas

> **Write templates. Generate code. Never write boilerplate again.**

`carpathia` is a command-line tool that connects to a PostgreSQL or MariaDB database, extracts its schema (tables, views, materialized views, columns, constraints), and generates code from Tera templates you define. It is language-agnostic: the engine renders whatever your templates describe — Rust, SQL, TypeScript, documentation, anything.

It is **not an ORM** and never will be. carpathia is declarative: you decide what gets generated and what it looks like.

A built-in hash-based cache makes regeneration fast — only entities whose schema or template changed are re-rendered, and rendered files whose template or database object disappeared are cleaned up. Generated output is deterministic, so it checks cleanly into git.

Currently supported: PostgreSQL 13–18 and MariaDB 10–13 (MySQL and SQLite are planned). Functional but in beta — use it, test it, and help shape its future! 🚀


## Example Output
Want to see what carpathia produces before writing a single template? The carpathia-templates/examples directory contains generated output from real schemas:
pagila — rendered from the PostgreSQL  Pagila sample schema
sakila — rendered from the Sakila sample schema on MariaDB
Each directory shows what the same templates produce for the four output categories:

  
    
| Output | What it shows |
|-----------|---------------|
| markdown | [Pagila Schema documentation](../carpathia-templates/examples/pagila/markdown/index.md) or [Sakila Schema documentation](../carpathia-templates/examples/sakila/markdown/index.md) generated as Markdown   |
| mermaid | [Pagila ER diagrams](../carpathia-templates/examples/pagila/mermaid/erd.mmd) or [Sakila ER diagrams](../carpathia-templates/examples/sakila/mermaid/erd.mmd) generated as Mermaid sources |
| svg | [Pagila Schema diagrams](../carpathia-templates/examples/pagila/svg/erd.svg) or [Sakila Schema diagrams](../carpathia-templates/examples/sakila/svg/erd.svg) generated as SVG |
| rust_lib | A sqlx-based [Pagila Rust data-access library](../carpathia-templates/examples/pagila/rust_lib/) or [Sakila Rust data-access library](../carpathia-templates/examples/sakila/rust_lib/) (FromRow structs, FK navigation, update methods, view filters) |


Note: The rust_lib output is illustrative — it shows where code generation could take you, but is not guaranteed to compile as-is. The documentation and diagram outputs (markdown, mermaid, svg) are complete, ready-to-use examples of schema-driven generation.

Browse the examples to get a feel for the generated style, then unpack a pack with --init-template and make it your own.


## 📦 The carpathia Workspace


| Crate                                                                                       | Role                                                                              |
| ------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------- |
| [`carpathia-cli`](https://github.com/sdoerig/carpathia/tree/main/carpathia-cli)             | Command-line tool (this crate, binary name `carpathia`)                           |
| [`carpathia-core`](https://github.com/sdoerig/carpathia/tree/main/carpathia-core)           | Reusable engine: introspection, caching, template execution                       |
| [`carpathia-adr`](https://github.com/sdoerig/carpathia/tree/main/carpathia-adr)             | The Abstract Database Representation — the contract your templates render against |
| [`carpathia-templates`](https://github.com/sdoerig/carpathia/tree/main/carpathia-templates) | Bundled template packs (e.g. the sqlx-based `rust_lib` pack)                      |


Prefer a library? Use `carpathia-core` directly in your build scripts or CI pipelines.

## 🚀 Quick Start

### 1. Install

Build from source:

```bash
git clone https://github.com/sdoerig/carpathia.git
cd carpathia
cargo build --release
# binary: target/release/carpathia
```

You'll also need a database server with a schema to generate from — the [Pagila](https://github.com/devrimgunduz/pagila-src) sample database works great for PostgreSQL; for MariaDB, a Sakila-style fixture does the job.

### 2. Unpack a Template Pack (Optional)

You don't have to write templates from scratch — carpathia ships an example pack for a sqlx-based Rust data-access library:

```bash
carpathia --init-template rust-lib --template-directory ./templates
```

The unpacked templates are now **yours**: edit them, extend them, or replace them entirely. For the template naming conventions and the data available inside templates, see the [`carpathia-adr`](https://github.com/sdoerig/carpathia/tree/main/carpathia-adr) README.

### 3. Discover Your Types

Generate a skeleton type-mapping file containing every type your schema uses:

```bash
# PostgreSQL
carpathia execute \
    --db-type postgres \
    --db-host localhost --db-port 5432 \
    --db-username postgres --db-password postgres \
    --db-name pagila \
    --print-db-types > carpathia_type_mapping.json

# MariaDB (uses the `mysql` db-type and the MariaDB port 3306)
carpathia execute \
    --db-type mysql \
    --db-host localhost --db-port 3306 \
    --db-username root --db-password my-secret \
    --db-name sakila \
    --print-db-types > carpathia_type_mapping.json
```

Fill in the `u_type` (your target type) and `u_import` (the import it needs) pairs:

```json
{
  "version": "0.1.0",
  "type_mapping": {
    "integer": { "u_import": "", "u_type": "i32" },
    "boolean": { "u_import": "", "u_type": "bool" },
    "timestamp with time zone": { "u_import": "chrono::{DateTime, Utc}", "u_type": "DateTime<Utc>" }
  },
  "db_to_code_names_mapping": {
    "match": "match_table"
  }
}
```

`db_to_code_names_mapping` renames database identifiers to language-safe names — every table, column, and constraint gets a `u_`-prefixed counterpart your templates can use. The type names in the mapping are the ones your database reports — run `--print-db-types` once per database type, because PostgreSQL and MariaDB report different type names.

Regenerating the skeleton with `--print-db-types` (or `get_db_types`) does **not** discard your work. If a type-mapping file already exists, its entries are **merged** into the freshly extracted mapping:

- Every database type found in the current schema is listed in the output.
- Types you have already mapped keep your `u_type` / `u_import` values unchanged.
- New types that are not in your mapping yet are left blank for that database type.

This means you can safely re-run `--print-db-types` after a schema change and provide your previous mapping file.

Your existing mappings survive the round-trip, and the result contains only the types the schema actually uses — types you mapped once but that have disappeared from the schema are dropped from the merged file. If no tables are found in the database, the call fails with an error instead of producing an empty mapping.


### 4. Inspect the Template Contract (Optional)

Not sure what data your templates receive? Print it:

```bash
# what templates see (--print-schema)
carpathia execute --db-host localhost --db-port 5432 \
    --db-username postgres --db-password postgres --db-name pagila \
    --print-schema

# the full internal representation, for debugging (--print-internal-schema)
carpathia execute --db-host localhost --db-port 5432 \
    --db-username postgres --db-password postgres --db-name pagila \
    --print-internal-schema
```

The printed structure is a contract: any field prefixed with `u_` is one you define via the type mapping file. Use them or ignore them — up to you.

### 5. Generate

```bash
# PostgreSQL
carpathia execute \
    --db-type postgres \
    --db-host localhost --db-port 5432 \
    --db-username postgres --db-password postgres \
    --db-name pagila \
    --template-directory ./templates \
    --output-directory ./generated

# MariaDB
carpathia execute \
    --db-type mysql \
    --db-host localhost --db-port 3306 \
    --db-username root --db-password my-secret \
    --db-name sakila \
    --template-directory ./templates \
    --output-directory ./generated
```

A minimal example template (`templates/tables.rs.tera`), rendered once per table:

```jinja
#[derive(Debug, Clone)]
pub struct {{ table.u_table_name | capitalize }} {
    {%- for attr in table.attributes %}
    pub {{ attr.u_column_name }}: {{ attr.u_type }},
    {%- endfor %}
}
```

Run it again after changing the schema or a template: only what changed is regenerated. Use `--cache-modus bypass-cache` to force regeneration of everything.

## 📖 Reference

### Global Options

```
carpathia [OPTIONS] [COMMAND]

--output-directory <DIR>          where generated code goes [default: ./generated_files]
--template-directory <DIR>        where your Tera templates live [default: ./tera/rust_lib]
--carpathia-type-mapping-file <FILE>  type mapping JSON [default: carpathia_type_mapping.json]
--cache-file <FILE>               hash cache location [default: ./carpathia_cache.json]
--init-template <TEMPLATE>        unpack a bundled template pack [rust-lib, mermaid, markdown, svg, none]
-h, --help                        print help
-V, --version                     print version
```

### `execute` Subcommand

```
carpathia execute [OPTIONS] --db-host <HOST> --db-port <PORT> \
    --db-username <USER> --db-password <PASSWORD> --db-name <NAME>

--db-host <HOST>           database host
--db-port <PORT>           database port
--db-username <USER>       database user — read-only access is sufficient
--db-password <PASSWORD>   database password
--db-name <NAME>           database to generate code for
--db-type <TYPE>           `postgres` (PostgreSQL 13–18) or `mysql` (MariaDB 10–13) [default: postgres]
--cache-modus <MODUS>      `use-cache` (default) or `bypass-cache`
--print-schema             print the JSON your templates receive, then exit
--print-internal-schema    print the internal representation (debugging), then exit
--print-db-types           print a skeleton type-mapping file, then exit
```

> **MariaDB note:** MariaDB is selected with `--db-type mysql` (MariaDB speaks the MySQL protocol). MariaDB support covers primary, foreign and composite keys.

## 📜 License

Licensed under [Apache-2.0](./LICENSE-APACHE) and/or [MIT](./LICENSE-MIT). 

## 🤝 Contributing

Contributions follow the [Developer Certificate of Origin](https://github.com/sdoerig/carpathia/blob/main/DCO.md) (DCO 1.1). Sign off your commits with:

```bash
git commit -s -m "Your commit message"
```
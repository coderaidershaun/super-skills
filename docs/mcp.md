# The super-skills MCP server

`super-skills mcp` is one MCP server on stdio with four tools. An orchestrator uses them in this order. It calls `search` with one request form for each task: a JSON object that describes the task with facts, terms of the vocabulary and a few needs in its own words. The section on `search` below explains both. It calls `describe` for the detail of the candidates. It calls `ingest` to copy the chosen skills into a store folder of the project, and `ingest` answers that folder as `dir`. Then the orchestrator hands each worker the paths of its files under `dir`.

An agent harness is the program that runs a model with tools, such as Claude Code, Codex, Antigravity or Cursor. No harness scans the store, so no harness lists these files as its own skills. An agent reads a skill file only when an orchestrator gives it the path.

This page is for the author of an orchestrator. The request form and the lookups of `search` are in `docs/search.md`. How to register the server in each harness is in `docs/harnesses.md`.

## Start the server

```console
super-skills mcp [--library <folder>]... [--only] [--store <dir>]
```

| Option | What it does |
| --- | --- |
| `--library <folder>` | A folder of skill folders. Give it more than once for several folders. When two folders hold a skill of the same name, the earlier folder wins for the whole skill. The library embedded in the binary comes after every folder. |
| `--only` | Leave the embedded library out. It needs a `--library`. |
| `--store <dir>` | Where `ingest` writes, relative to the `root` of each call. Left out, `.super-skills`. It must be a relative path below `root`: a store that is absolute, holds `..` or is `.` makes each `ingest` call refuse with `bad_arguments`. |

The server speaks MCP over stdin and stdout and exits 0 when its stdin closes. Wrong use of the command, such as `--only` with no `--library` or a library folder that does not exist, exits 2 with an `error:` line on stderr.

`super-skills init [claude|codex|agy|cursor]` writes the project registration of one harness, with the right `--store`, or of all four when no harness is named. `super-skills call <tool>` runs one tool with no MCP client: it reads the JSON arguments on stdin and prints the same bytes that the server answers, as one line. It exits 0 with an answer and 1 with a refusal.

The server offers tools only. Its `instructions` tell a model the order above in a few sentences.

## Rules for every tool

- An answer is one JSON text block. There is no `structuredContent`.
- A refusal is a result with `isError: true` and the one text block `{"code": "...", "message": "..."}`. A program branches on `code`. The `message` is for a person. A bad argument is a refusal too, not an MCP error. Two calls get an MCP error before any tool runs: a tool name that `tools/list` does not hold (`-32602`), and `arguments` that is not a JSON object, which MCP does not allow.
- The folders are read again on each call, so a changed file shows at once.
- The annotations let a headless run call each tool with no approval. `head`, `search` and `describe` have `readOnlyHint: true`, `idempotentHint: true` and `openWorldHint: false` (closed world: they touch nothing outside the server). `ingest` has `readOnlyHint: false`, `destructiveHint: false`, `idempotentHint: true` and `openWorldHint: false`.
- Sizes: `tools/list` is at most 6,000 bytes. `ingest` answers at most 10,000 bytes. `head` does not bound its answer; over the embedded library, with every part of `include`, it answers about 7,400 bytes. `describe` answers at most 10,000 bytes, except one skill whose detail alone is larger; see `describe` below. The result of one `search` form is at most 2.5 bytes for each token of its `token_budget`, which is 5,000 bytes at the default budget of 2,000 tokens for a page of 10. Two things are not counted in that bound: the `url` of each item, and a page marked `over_budget`, which is over it.

Some harnesses move a tool result over 10,240 bytes to a file and give the model only its path. One `search` form at the default budget can pass that size, because the bound above is 25,000 bytes for each form before the `url` of each of its items: the default budget, 1000 tokens for each item of `limit`, is set so that a page holds every item with all its fields. On such a harness, lower `limit` or `token_budget`, and send one form in each `search` call.

| Code | When | What the caller does |
| --- | --- | --- |
| `bad_arguments` | The arguments do not have the right form, such as an unknown field, a relative `root`, a path that leaves the store, more than 50 files, or an `ingest` answer over 10,000 bytes. A server whose `--store` leaves `root` also refuses each `ingest` with it. | Correct the call, or the `--store` of the server. |
| `not_found` | No served library holds the skill, or the skill has no such file. | Search again. |
| `bad_cursor` | The `cursor` cannot be read, or belongs to another request. | Search again without it. |
| `stale_cursor` | The library changed since the cursor was made. | Search again without it. |
| `changed` | The `version` given to `ingest` is not the library's, or a file changed during the call. | Search again, then ingest. |
| `store_changed` | A file of the store holds other bytes than the library serves, or a link, a temp file that the call did not make, or another kind of entry is in the place of a store folder or file. | A person looks at the path in the message. The store is a cache: deleting it is safe. |
| `unwritable` | The system does not let the server make, write or read a folder or file of the store, such as a folder with no write permission or a full disk. | A person frees space or gives write permission to the path in the message, then the call is sent again. |
| `unreadable` | A file or a folder of a library cannot be read. | Report it. |
| `search_failed` | The keyword search failed. | Report it. |

`super-skills call` has one more code, `unknown_tool`, for a name that is no tool.

## The four tools

### `head`

Takes nothing, or `include` with any of `"vocabulary"`, `"names"`, `"skipped"` and `"tree"`.

Answers `protocol` (`skills/2`), `library` (the name of the first library), `version`, `skills` (how many are served), `vocabulary` (`"2"`) and `engine`. `include` adds the terms of the vocabulary, the name of each skill, the folders left out, and each category with its skills. `version` is `sha256:` and 64 hex digits; it changes when a served file changes. `head` refuses with `bad_arguments` or `unreadable`.

### `search`

Takes `requests` (required: one request form for each task), `limit`, `cursor`, `kinds`, `categories`, `token_budget` and `keep_hashes`. The vocabulary is the fixed set of terms that a form may use, such as the activity `fix` or the touches term `retry`. `head` with `include: ["vocabulary"]` lists them, and `docs/search.md` explains them. The schema in `tools/list` declares every field of a form and names every term.

Answers `index_version`, which is the same value as `version`, and one result for each form. A result holds ranked items, each with its `url`, `tier`, `placement` and, for a keyword match, a `confirm` question. It also holds `more`, the number of items left for later pages, a `cursor` that gives the next page, and `gaps`. `docs/search.md` gives every field. `search` refuses with `bad_arguments`, `bad_cursor`, `stale_cursor`, `unreadable` or `search_failed`.

### `describe`

Takes `skills`, a list of 1 or more skill names.

Answers `version`, `skills` and `more`. `skills` holds the detail of each skill in the order asked, and never the text of a skill. Each detail holds:

- `skill`, `library` and `url`;
- `description` and `when_to_use`;
- `kind`, `category`, `claims`, `scope`, `not_when`, `intents` and `placement`;
- `relations`, with any of `requires`, `replaces` and `open_when`;
- `layer`, which is `atom`, `molecule` or `organism`, and `links`, the names of the served skills that the skill links to, in name order. A link is a name of `requires`, or the `skill` of an `open_when` item, that is not the skill itself. An atom has no links; a molecule links only to atoms; an organism links to at least one skill that is not an atom;
- `sha256` and `words` of `SKILL.md`, where `words` counts the words after the header;
- `files`: every other file, each with `path`, `role`, `language`, `when`, `words` and `sha256`.

A skill with no `metadata` in its header has no `kind`, `category`, `claims`, `scope`, `not_when`, `intents`, `placement` or `relations`. A text or a list with no value is left out. A skill with `metadata` always has `claims` (with `facts`, `{}` when it claims no fact), `scope` and `relations`, each `{}` when it holds nothing, so a caller reads one shape.

`describe` adds skills to the answer until the next one would take it over 10,000 bytes. `more` lists the names it did not reach, in the order asked. To go on, call `describe` again with the names under `more`. The first skill of a call is always answered, so each call makes progress. So one skill whose detail alone is over 10,000 bytes is answered whole, over the limit. `check` does not bound how many files a skill has, so a library from outside can hold such a skill; the largest skill of the embedded library is about 6,100 bytes.

A name that no served library holds refuses the whole call with `not_found`, and the message names it. `describe` also refuses with `bad_arguments` or `unreadable`.

### `ingest`

Takes:

| Field | What it takes |
| --- | --- |
| `root` | Required. The absolute path of the project or worktree. It must be a folder that exists. |
| `items` | Required, with at least one item. A list of `{"skill": ..., "file": ...}`. `file` is a path inside the skill, as `describe` lists it, or `SKILL.md`. With no `file`, every file of the skill. |
| `version` | Optional. The `version` that you searched. Another version refuses with `changed`, so you never ingest files that the search did not see. |

It copies each file to `<root>/<store>/<first 12 hex digits of version>/<skill>/<file>`. Then it answers `version`, `dir` (the folder that holds the skill folders) and `files`: one `{skill, file, sha256}` for each file, in the order the items named them, each once.

The rules of the store:

- `ingest` only adds. A file that is there with the same bytes is left as it is. A file that is there with other bytes refuses the whole call with `store_changed`, and that call writes nothing.
- The checks of the arguments and of the place of each file run before the first write, so a call that they refuse writes nothing. A temp file that the call did not make, or another writer that changes the store during the call, can make the call refuse with `store_changed` after the `.gitignore`, folders or some files are written. A write that fails part way, such as on a full disk or a folder with no write permission, refuses with `unwritable` and leaves the files already written. Each of them holds the bytes of its version, and a second call writes the rest.
- Each file is written to a temp file beside it and then renamed. A reader never sees half a file. Two servers that ingest into one root at once write the same bytes to each path, so every file ends with the answered sha256.
- It never follows a link below `root`. Every folder between `root` and a file must be a real folder, and the file must be a real file. A link in either place refuses the call with `store_changed`.
- A `skill` or `file` that would leave the store, such as `../x`, refuses with `bad_arguments`.
- It removes nothing but its own temp file after a write that fails.
- It makes the store and a `.gitignore` in it that holds the one line `*`, when they are missing. A `.gitignore` that is there is left as it is.

One call copies at most 50 files. More refuses with `bad_arguments`, and the message says how to split the call: name single files with `file`, or send fewer skills in each call. A call whose answer would pass 10,000 bytes, because of long skill or file names, refuses with `bad_arguments` in the same way, before any write.

## The store

```text
<root>/
  <store>/                    .super-skills by default, or --store
    .gitignore                the one line *
    5fd1754111fd/             the first 12 hex digits of version: this is dir
      fx-coding-rules/
        SKILL.md
        rust.md
```

A path in the store always holds the same bytes, because the folder name comes from the library version, and that version is a hash of every served file. So two jobs at once cannot change each other's files, and there is no manifest. When the library changes, its files go to a new version folder, and the old one stays until a person deletes it.

`<store>` must be a folder that no harness scans: `.claude/super-skills` for Claude Code, `.agents/super-skills` for Codex and Antigravity, `.super-skills` for others. `super-skills init` sets it.

The text of a skill points to another file as `<skill>/<file>.md`. That is a path from `dir`.

## A worked session

These calls go to a server started with `--only --library tests/fixtures/skills-search`, a folder of 15 test skills of this repo. The project is at `/work/app`. Long answers are cut, and `…` marks each cut.

1. Read the library version.

   ```json
   → head {}
   ← {"protocol":"skills/2","library":"skills-search","version":"sha256:5fd1754111fdc79505c52648a65a3166e2f9c4ea774fb629d7d4c57eb71f1f8d","skills":15,"vocabulary":"2","engine":"super-skills/0.1.0 sqlite/3.54.1"}
   ```

2. Search with one form for the task. `facts` holds what is true of the task, `activity` is a term of the vocabulary, and `needs` holds the task's own words for a keyword search.

   ```json
   → search {"requests":[{"id":"t1","facts":{"writes_code":true},"activity":"fix","needs":["write the failing test first"]}],"limit":3}
   ← {"index_version":"sha256:5fd17541…","results":[{"request":"t1","items":[
       {"skill":"fx-coding-rules","library":"skills-search","url":"skill://skills-search/coding-standards/fx-coding-rules/SKILL.md","kind":"rule","category":"coding-standards","slot":"rule","tier":"A",…},
       {"skill":"fx-debugging","library":"skills-search","url":"skill://skills-search/testing/fx-debugging/SKILL.md","kind":"method","category":"testing","slot":"method","tier":"B",…},
       {"skill":"fx-test-first","library":"skills-search","url":"skill://skills-search/testing/fx-test-first/SKILL.md","kind":"method","category":"testing","slot":"method","tier":"B",…}],"more":1,…}]}
   ```

3. Describe a candidate to decide which of its files the worker needs.

   ```json
   → describe {"skills":["fx-coding-rules"]}
   ← {"version":"sha256:5fd17541…","skills":[{"skill":"fx-coding-rules","library":"skills-search",
       "url":"skill://skills-search/coding-standards/fx-coding-rules/SKILL.md","description":"Rules for names, types and function signatures in any language.",…,
       "kind":"rule","category":"coding-standards",…,"sha256":"4f1cae6d…","words":14,"files":[
       {"path":"go.md","role":"language","language":"go","words":12,"sha256":"fc858c2e…"},
       {"path":"rust.md","role":"language","language":"rust","words":9,"sha256":"123ebac7…"}]}],"more":[]}
   ```

4. Ingest the chosen files, bound to the version that you searched.

   ```json
   → ingest {"root":"/work/app","version":"sha256:5fd1754111fdc79505c52648a65a3166e2f9c4ea774fb629d7d4c57eb71f1f8d",
             "items":[{"skill":"fx-coding-rules","file":"SKILL.md"},{"skill":"fx-coding-rules","file":"rust.md"}]}
   ← {"version":"sha256:5fd1754111fdc79505c52648a65a3166e2f9c4ea774fb629d7d4c57eb71f1f8d","dir":"/work/app/.super-skills/5fd1754111fd","files":[
       {"skill":"fx-coding-rules","file":"SKILL.md","sha256":"4f1cae6d…"},
       {"skill":"fx-coding-rules","file":"rust.md","sha256":"123ebac7…"}]}
   ```

5. Read a file under `dir`, or give its path to the worker.

   ```console
   $ head -3 /work/app/.super-skills/5fd1754111fd/fx-coding-rules/SKILL.md
   ---
   name: fx-coding-rules
   description: Rules for names, types and function signatures in any language.
   ```

## Why there are no prompts, no resources and no `get`

The library's skills must never show up as skills of the harness. A harness lists MCP prompts and MCP resources to its user and model by itself, and the MCP Skills extension exists so that a server can offer skills that a harness loads as its own. So the server offers none of them. Its capabilities hold `tools` only, and a request for prompts or resources gets the MCP error `-32601`.

There is no `get` tool that answers the text of a skill. Text in a tool result goes into the context of the orchestrator, which only chooses skills. `ingest` puts the text on disk instead, where a worker reads exactly the files it was given. A caller that wants the text calls `ingest` and reads the file.

## The client crate: `super-skills-client`

`client/` holds the crate `super-skills-client`. It starts the real `super-skills mcp` binary as a child process and speaks MCP to it over stdio, as a harness does. The tests of `tests/server/` go through it, but for two that write raw stdio. It is not published (`publish = false`). An orchestrator written in Rust can depend on it by path, or copy `client/src/lib.rs`, which is one file of about 170 lines on `rmcp`, `tokio` and `serde_json`.

```rust
use serde_json::json;
use super_skills_client::{Answer, Server};

async fn skills_for_one_task(root: &str) -> Result<(), Box<dyn std::error::Error>> {
    // Spawn the binary with piped stdin and stdout, and run the MCP handshake.
    let server = Server::start("super-skills", ["mcp", "--store", ".super-skills"]).await?;

    let found: Answer = server
        .call("search", json!({ "requests": [{ "id": "t1", "activity": "fix" }] }))
        .await?;
    // `is_error` is the `isError` mark; `text` is the one JSON text block.
    assert!(!found.is_error, "{}", found.text);

    // Copy the files of one skill of the embedded library.
    let copied = server
        .call("ingest", json!({ "root": root, "items": [{ "skill": "code-tdd" }] }))
        .await?;
    println!("{}", copied.text);

    server.stop().await?; // Closes the child's stdin and waits for it to exit.
    Ok(())
}
```

| Item | What it does |
| --- | --- |
| `Server::start(program, arguments)` | Starts `program` with `arguments` and runs the `initialize` handshake. Its stderr stays the caller's. |
| `server.initialize_result()` | The `initialize` result as JSON: `protocolVersion`, `capabilities`, `serverInfo`, `instructions`. |
| `server.list_tools()` | The `tools/list` result as JSON. |
| `server.call(name, arguments)` | One tool call. `arguments` must be a JSON object. Gives an `Answer { text, is_error }`. |
| `server.stop()` | Closes the child's stdin and gives its exit status. |

A call gives `ClientError::NotOneTextBlock` for a result that is not exactly one text block with no `structuredContent`, so an `Answer` always has the form of the rules above. An MCP error, such as an unlisted tool name, is `ClientError::Request`. The other variants are `Spawn`, `Handshake`, `ArgumentsNotObject`, `Shutdown` and `Wait`.

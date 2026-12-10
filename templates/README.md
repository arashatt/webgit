# cgit-style Askama templates

Put `templates/` next to your `Cargo.toml` and serve `static/` at `/static`.
This folder is separate from the gitweb-style set in the parent folder.

## Routes (cgit's URL scheme, axum 0.8 syntax)

| Route | Template | Query parameters |
|---|---|---|
| `/` | `project_list.html` | `q`, `s` = name / desc / owner / idle, `ofs` |
| `/about/` | `site_about.html` | |
| `/{repo}/` | `summary.html` | `h` |
| `/{repo}/about/` | `about.html` | `h` |
| `/{repo}/refs/` | `refs.html` | `h` |
| `/{repo}/log/`, `/{repo}/log/{*path}` | `log.html` | `h`, `ofs`, `showmsg=1`, `follow=1`, `qt` = grep / author / committer / range, `q` |
| `/{repo}/tree/`, `/{repo}/tree/{*path}` | `tree.html` for a directory, `blob.html` for a file | `h`, `id` |
| `/{repo}/blame/{*path}` | `blame.html` | `h`, `id` |
| `/{repo}/commit/`, `/{repo}/commit/{*path}` | `commit.html` | `id`, `h`, `context`, `ss`, `dt` |
| `/{repo}/diff/`, `/{repo}/diff/{*path}` | `diff.html` | `id`, `id2`, `h`, `context`, `ss`, `dt` |
| `/{repo}/stats/` | `stats.html` | `h`, `period` = w / m / q / y |
| `/{repo}/tag/` | `tag.html` | `h` = tag name |
| `/{repo}/atom/` | `atom.xml` | `h` |
| `/{repo}/patch/`, `/{repo}/plain/{*path}`, `/{repo}/snapshot/{name}` | none (plain responses) | `id`, `h` |

- `h` is a ref name; `id` is an explicit commit id and wins over `h` when both are given.
- Like cgit, tree and blob share one route: the handler picks the template by object type.
- In axum 0.8 `{*path}` needs at least one character, so register the root variants
  (`/{repo}/tree/`, `/{repo}/log/`, `/{repo}/commit/`, `/{repo}/diff/`) as separate routes.
- `dt=2` means "stat only" (no patch body) and `ss=ignore` means ignore whitespace.

## Template inheritance

```
base.html
├── error.html
├── index_base.html
│   ├── project_list.html
│   └── site_about.html
└── repo_base.html
    ├── summary, refs, log, tree, blob, blame
    └── commit, diff, tag, stats, about
partials: logo.html, _panel.html (diff options), _diff.html (diffstat + diff)
standalone: atom.xml
```

No block is nested inside another block. `base.html` blocks: `title`, `head`, `header`,
`tabs`, `path_bar`, `content`, `footer`. `path_bar` is the grey bar between the tabs and the
content that log (with a path), diff (with a path), tree, blob and blame fill in.

`commit.html` and `diff.html` include `_panel.html` and `_diff.html`, so their structs need
`opts`, `diffstat` and `patches` fields.

## Shared header data

- Pages extending `repo_base.html` need `repo`, `head`, `branches`, `active`, `description`,
  `owner`, `has_stats`, `has_about`, `search_type`, `search_text`, `footer`
  (see the comment in `repo_base.html` and `src/ctx.rs`). Page structs must not reuse those names.
- Pages extending `index_base.html` need `title`, `subtitle`, `query`, `has_site_about`, `active`, `footer`.

## Shared item types (field lists)

- BranchOpt: `name`, `selected: bool`
- Deco: `kind` (css class: `branch-deco` / `tag-deco` / `tag-annotated-deco` / `remote-deco` / `deco`), `name`, `url`
- LogRow: `id`, `path`, `age`, `age_class`, `date`, `subject`, `message`, `author`, `files`, `insertions`, `deletions`,
  `refs: Vec<Deco>`, `graph: Vec<GraphSeg>`, `graph_pre: Vec<GraphLine>`, `graph_pad: Vec<GraphLine>`
- GraphLine: `segs: Vec<GraphSeg>`; GraphSeg: `text`, `color` (0 = none, 1..=6)
- BranchRow: `name`, `commit_id`, `subject`, `author`, `age`, `age_class`, `date`
- TagRow: `name`, `annotated: bool`, `commit_id`, `snapshot_name`, `author`, `age`, `age_class`, `date`
- RepoGroup: `name`, `repos: Vec<RepoRow>`; RepoRow: `name`, `description`, `owner`, `idle`, `age_class`, `sublevel: bool`
- PagerLink: `label`, `title`, `url`, `current: bool`
- PathPart: `name`, `path`
- TreeEntry: `name`, `path`, `mode`, `size`, `is_dir`, `is_submodule`
- HexRow: `offset`, `hex`, `ascii`
- BlameLine: `commit_id`, `short_id`, `summary`, `author`, `date`, `text`, `first: bool`
- CommitDetail, DiffOpts, DiffStat, StatFile, DiffFile, Hunk, DiffLine, TagDetail, StatRow, FeedEntry:
  see the comment at the top of the template that uses them.

`age_class` is one of `age-mins`, `age-hours`, `age-days`, `age-weeks`, `age-months`, `age-years`.

## Features that are data-driven or optional

- **Commit graph** (`show_graph` on the log page): you supply the graph segments per row.
- **Follow** (`follow=1`): pass `follow_links` to `tree.html`, keep `&follow=1` in the log `page_url`, and set
  `LogRow.path` to the file's name at that commit.
- **Remote branches**: add them as extra `BranchRow` entries (e.g. `origin/main`).
- **Files / Lines columns**: switch with `show_files` / `show_lines` on the log and summary pages.
- **Blame**: only link to it when you enabled it (`show_blame`); cgit has it off by default.

## Things to know

- **Blob lines:** each element of `lines` in `blob.html` must keep its trailing newline
  (`content.split_inclusive('\n')`), because the code column prints them back to back.
- **About pages:** `readme_html` is printed with `|safe`; sanitize it first.
- **Written from memory, not checked against cgit's output:** the blame, tag and stats page layouts.
- **The `..` row in `tree.html`** is optional (`parent_path: None` leaves it out); I have not confirmed
  that cgit prints one.
- **Not included:** side-by-side diff mode, git notes, source/commit/about filters (they emit html you
  would have to pass through `|safe`), favicon and custom header/footer includes.
- **Logo:** `logo.html` is a simple inline SVG placeholder; replace it with your own.

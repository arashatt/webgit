use crate::git::repository::Repository;
use askama::Template;
use git2::{ErrorCode::NotFound, ObjectType};
use     serde::Serialize;

//PathPart is flawed, path should be vector of String. so that html file seprates each with /. TODO!
#[derive(Debug)]
struct PathPart {
    name: String,
    path: String,
}

impl PathPart {
    fn new(path: String) -> Vec<Self> {
        let mut result = Vec::new();
        let path_parts: Vec<String> = path.split("/").map(|i| i.to_owned()).collect();
        for i in 0..path_parts.len() {
            result.push(Self {
                name: path_parts.get(i).unwrap().to_owned(),
                path: path_parts
                    .iter()
                    .take(i + 1)
                    .map(|item| format!("{}/", item))
                    .collect(),
            });
        }
        result
    }
}

struct BranchOpt {
    name: String,
    selected: bool,
}
macro_rules! with_ctx {
    ($($page:ident),+ $(,)?) => {$(
        impl std::ops::Deref for $page {
            type Target = RepoBase;
            fn deref(&self) -> &RepoBase{
                &self.base
            }
        }
    )+};
}

/*
 * Every page extending this template needs these fields (put them in one shared
 * RepoCtx struct and Deref to it, see src/ctx.rs). Page structs must NOT reuse
 * these names for their own fields.
 *   repo: String                   e.g. "linux.git"
 *   head: String                   current ref (branch/tag name), never empty
 *   branches: Vec<BranchOpt>       BranchOpt { name, selected: bool }  (branch switcher)
 *   active: &'static str           summary | refs | log | tree | commit | diff | stats | about
 *   description: String
 *   owner: String
 *   has_stats: bool                show the stats tab
 *   has_about: bool                show the about tab
 *   search_type: String            grep | author | committer | range
 *   search_text: String
 */
pub struct RepoBase {
    repo: String,
    head: String,
    branches: Vec<BranchOpt>,
    description: String,
    owner: String,
    has_stats: bool,
    has_about: bool,
    search_type: String,
    search_text: String,
    footer: String,
}

impl RepoBase {
    pub fn new(repo: &Repository) -> Self {
        // let tree = repo.tree().unwrap();
        Self {
            repo: repo.name().clone(),
            head: "".to_owned(),
            branches: repo
                .repo()
                .unwrap()
                .branches(None)
                .unwrap()
                .into_iter()
                .map(|item| {
                    let (x, _) = item.unwrap();
                    BranchOpt {
                        name: x.name().unwrap().unwrap().to_owned(),
                        selected: false,
                    }
                })
                .collect(),
            description: "TODO".to_owned(),
            owner: "owner TODO".to_owned(),
            has_stats: false,
            has_about: false,
            search_type: "".to_owned(),
            search_text: "".to_owned(),
            footer: "".to_owned(),
        }
    }
}

struct TreeEntry {
    name: String,
    path: String,
    mode: String,
    size: usize,
    is_dir: bool,
    is_submodule: bool,
}

impl From<&git2::TreeEntry<'_>> for TreeEntry {
    fn from(tree_entry: &git2::TreeEntry<'_>) -> Self {
        let num2str = |a: i32| match a {
            0o100644 => "-rw-r--r--".to_owned(),
            0o100755 => "Executable file".to_owned(),
            0o120000 => "lrwxrwxrwx".to_owned(),
            0o040000 => "d---------".to_owned(),
            _ => a.to_string(),
        };

        Self {
            name: tree_entry.name().unwrap().to_owned(),
            path: "TODO placeholder".to_owned(),
            mode: num2str(tree_entry.filemode()),
            size: 0, // TODO!
            is_dir: tree_entry.kind().unwrap() == git2::ObjectType::Tree,
            is_submodule: tree_entry.kind().unwrap() == git2::ObjectType::Commit,
        }
    }
}

impl TreeEntry {
    pub fn set_size(&mut self, size: usize) {
        self.size = size;
    }
    pub fn set_path(&mut self, path: String) {
        self.path = path;
    }
}
/*
  active = "tree"
  Fields:
    path: String                   current directory, "" at the root
    path_parts: Vec<PathPart>      PathPart { name, path }, empty at the root
    parent_path: Option<String>    None at the root, Some("") for a top-level dir, else the parent dir
    entries: Vec<TreeEntry>
      TreeEntry { name, path, mode, size, is_dir, is_submodule }
      mode: "d---------" / "-rw-r--r--" / "lrwxrwxrwx"; size: pre-formatted, "" for directories
    show_blame: bool               show the blame button on files
    follow_links: bool
*/

#[derive(Template)]
#[template(path = "tree.html")]
pub struct Tree {
    base: RepoBase,
    path: String,
    path_parts: Vec<PathPart>,
    parent_path: Option<String>,
    entries: Vec<TreeEntry>,
    show_blame: bool,
    follow_links: bool,
    active: &'static str,
}

impl Tree {
    pub fn new(repo: Repository, path: Option<String>) -> Result<Self, git2::Error> {
        let base = RepoBase::new(&repo);
        let pp = if let Some(ref p) = path {
            PathPart::new(p.clone())
        } else {
            vec![]
        };
        let tree = if let Some(ref p) = path {
            let (obj_type, obj) = repo.resolve(std::path::Path::new(&p))?;
            if !(obj_type == ObjectType::Tree) {
                return Err(git2::Error::from_str(&format!(
                    "Not a valid Directory {:?}",
                    obj_type
                )));
            }
            obj.into_tree().unwrap()
        } else {
            repo.tree()?
        };
        let internal_repo = repo.repo()?;
        let mut entries = Vec::<TreeEntry>::new();
        tree.walk(git2::TreeWalkMode::PreOrder, |name, entry| {
            let mut size = 0;
            if entry.kind() == Some(ObjectType::Blob) {
                let object: git2::Object<'_> = entry.to_object(internal_repo).unwrap();

                if object.kind() == Some(ObjectType::Blob) {
                    size = object.peel_to_blob().unwrap().size();
                }
            }
            let mut entry = TreeEntry::from(entry);
            entry.set_size(size);
            if pp.is_empty() {
                entry.set_path(entry.name.to_owned());
            } else {
                entry.set_path(format!(
                    "{}{}",
                    pp.last().unwrap().path.to_owned(),
                    entry.name
                ));
            }
            entries.push(entry);
            git2::TreeWalkResult::Skip
        })?;

        // entries.iter().for_each(|item| {dbg!(&item.path, &item.name);});
        //Getting Path Parts ready

        Ok(Self {
            base,
            path: path.unwrap_or_default(),
            path_parts: pp,
            parent_path: None,
            entries,
            show_blame: false,
            follow_links: false,
            active: "tree",
        })
    }
}

/*
*  active = "tree"    (cgit shows blobs under the tree tab)
*  Fields:
*    path: String                   full file path
*    path_parts: Vec<PathPart>      PathPart { name, path }, the last item is the file itself
*    blob_id: String
*    show_blame: bool               blame is enabled (adds a blame link for text files)
*    show_linenumbers: bool         enable-tree-linenumbers (on by default in cgit)
*    binary: bool
*    limit_error: String            non-empty when the blob is over the display limit, e.g.
*                                   "blob size (2048KB) exceeds display size limit (1024KB)."
*    lines: Vec<String>             text files: every element keeps its trailing newline
*                                   (use content.split_inclusive('\n'))
*    hex_rows: Vec<HexRow>          binary files: HexRow { offset, hex, ascii }, one row per 16 bytes,
*                                   formatted like hexdump -C (offset "0010", hex "de ad be ef ...")
*  Both text columns are built from the same `lines`. The line-number links are block
*  elements (see cgit.css), so the template needs no newlines inside the <pre> blocks.
*/

struct HexRow {
    offset: String,
    hex: String,
    ascii: String,
}
#[derive(Template)]
#[template(path = "blob.html")]
pub struct Blob {
    base: RepoBase,
    path: String,
    path_parts: Vec<PathPart>,
    blob_id: String,
    show_blame: bool,
    show_linenumbers: bool,
    binary: bool,
    limit_error: String,
    lines: Vec<String>,
    hex_rows: Vec<HexRow>,
    active: &'static str,
}

impl Blob {
    pub fn new(repo: Repository, path: String) -> Result<Self, git2::Error> {
        let base = RepoBase::new(&repo);
        let pp = PathPart::new(path.clone());

        let (obj_type, obj) = repo.resolve(std::path::Path::new(&path))?;
        if !(obj_type == ObjectType::Blob) {
            return Err(git2::Error::from_str(&format!(
                "Not a valid Blob {:?}",
                obj_type
            )));
        }
        let obj = obj.peel_to_blob()?;

        Ok(Self {
            base,
            path,
            path_parts: pp,
            blob_id: obj.id().to_string(),
            show_blame: false,
            show_linenumbers: false,
            binary: obj.is_binary(),
            limit_error: "".to_owned(),
            lines: String::from_utf8_lossy(obj.content())
                .split_inclusive('\n')
                .map(String::from)
                .collect(),
            hex_rows: vec![],
            active: "blob",
        })
    }
}
#[derive(Template)]
#[template(path = "error.html")]
pub struct Error {
    status: u16,
    message: String,
    message1: String,
}

impl From<git2::Error> for Error {
    fn from(err: git2::Error) -> Self {
        Self {
            status: 502,
            message: format!("ERROR CLASS:{:?}", err.class()),
            message1: format!("MESSAGE:{}", err.message()),
        }
    }
}

with_ctx!(Tree, Blob);

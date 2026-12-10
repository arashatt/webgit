use std::path::Path;

use git2::Index;
use git2::Object;
use git2::ObjectType;
use git2::Reference;
use git2::Repository as Repo;
use git2::Tree;

pub struct Repository {
    name: String,
    repo: Repo,
}

impl Repository {
    pub fn open(name: String) -> Result<Self, git2::Error> {
        let path_template = format!(
            "{}/{}",
            std::env::var("HOME").expect("Home variable doesn't exist"),
            name
        );
        let repo = Repo::open(&path_template)?;
        Ok(Self { name, repo })
    }
    pub fn repo(&self) -> Result<&Repo, git2::Error> {
        Ok(&self.repo)
    }
    pub fn head(&self) -> Result<Reference<'_>, git2::Error> {
        self.repo.head()
    }

    pub fn tree(&self) -> Result<Tree, git2::Error> {
        Ok(self.head()?.peel_to_tree().unwrap())
    }

    pub fn name(&self) -> &String {
        &self.name
    }
    pub fn index(&self) -> Result<Index, git2::Error> {
        Ok(self.repo.index().unwrap())
    }
    pub fn traverse(tree: Tree) {
        let traverse = tree.walk(git2::TreeWalkMode::PreOrder, |name, entry| {
            git2::TreeWalkResult::Skip
        });
    }

    pub fn resolve(&self, path: &Path) -> Result<(ObjectType, Object), git2::Error> {
        let object = self.tree()?.get_path(path)?;
        Ok((
            object.kind().unwrap(),
            object.to_object(self.repo().unwrap()).unwrap(),
        ))
    }
}

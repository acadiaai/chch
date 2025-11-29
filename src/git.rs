use anyhow::{Context, Result};
use git2::{Delta, Diff, DiffOptions, Repository};
use std::path::Path;

/// Status of a changed file
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileStatus {
    Added,
    Modified,
    Deleted,
    Renamed,
}

/// A file that has changed between two branches
#[derive(Debug, Clone)]
pub struct ChangedFile {
    pub path: String,
    pub status: FileStatus,
    #[allow(dead_code)]
    pub old_path: Option<String>, // For renames
}

/// Wrapper around a git repository
pub struct GitRepo {
    repo: Repository,
}

impl GitRepo {
    /// Open the repository at the given path or current directory
    pub fn open(path: Option<&Path>) -> Result<Self> {
        let repo = match path {
            Some(p) => Repository::open(p)?,
            None => Repository::open_from_env()
                .or_else(|_| Repository::discover("."))
                .context("Not in a git repository")?,
        };
        Ok(Self { repo })
    }

    /// Get the default base branch (main or master)
    pub fn default_base_branch(&self) -> Result<String> {
        // Try main first, then master
        for name in &["main", "master"] {
            if self.repo.find_branch(name, git2::BranchType::Local).is_ok() {
                return Ok(name.to_string());
            }
        }
        // Fall back to HEAD's upstream or just "main"
        Ok("main".to_string())
    }

    /// Get the current branch name
    pub fn current_branch(&self) -> Result<String> {
        let head = self.repo.head().context("Failed to get HEAD")?;
        if head.is_branch() {
            Ok(head.shorthand().unwrap_or("HEAD").to_string())
        } else {
            // Detached HEAD - return short commit hash
            let commit = head.peel_to_commit()?;
            Ok(commit.id().to_string()[..7].to_string())
        }
    }

    /// Get the list of files changed between base and head branches
    pub fn get_changed_files(
        &self,
        base_branch: &str,
        head_branch: Option<&str>,
    ) -> Result<Vec<ChangedFile>> {
        let base_tree = self.get_tree_for_ref(base_branch)?;
        let head_tree = match head_branch {
            Some(h) => Some(self.get_tree_for_ref(h)?),
            None => None, // Compare against working directory
        };

        let mut opts = DiffOptions::new();
        opts.ignore_whitespace(false);

        let diff: Diff = if let Some(ref head) = head_tree {
            self.repo
                .diff_tree_to_tree(Some(&base_tree), Some(head), Some(&mut opts))?
        } else {
            // Compare base to working directory (including staged + unstaged)
            self.repo
                .diff_tree_to_workdir_with_index(Some(&base_tree), Some(&mut opts))?
        };

        let mut files = Vec::new();

        for delta in diff.deltas() {
            let status = match delta.status() {
                Delta::Added => FileStatus::Added,
                Delta::Deleted => FileStatus::Deleted,
                Delta::Modified => FileStatus::Modified,
                Delta::Renamed => FileStatus::Renamed,
                Delta::Copied => FileStatus::Added,
                _ => continue, // Skip other statuses
            };

            let path = delta
                .new_file()
                .path()
                .or_else(|| delta.old_file().path())
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_default();

            let old_path = if status == FileStatus::Renamed {
                delta
                    .old_file()
                    .path()
                    .map(|p| p.to_string_lossy().to_string())
            } else {
                None
            };

            if !path.is_empty() {
                files.push(ChangedFile {
                    path,
                    status,
                    old_path,
                });
            }
        }

        // Sort by path
        files.sort_by(|a, b| a.path.cmp(&b.path));

        Ok(files)
    }

    /// Get the diff for a specific file
    pub fn get_file_diff(
        &self,
        base_branch: &str,
        head_branch: Option<&str>,
        file_path: &str,
    ) -> Result<Vec<DiffLine>> {
        let base_tree = self.get_tree_for_ref(base_branch)?;
        let head_tree = match head_branch {
            Some(h) => Some(self.get_tree_for_ref(h)?),
            None => None,
        };

        let mut opts = DiffOptions::new();
        opts.pathspec(file_path);
        opts.context_lines(3);

        let diff: Diff = if let Some(ref head) = head_tree {
            self.repo
                .diff_tree_to_tree(Some(&base_tree), Some(head), Some(&mut opts))?
        } else {
            self.repo
                .diff_tree_to_workdir_with_index(Some(&base_tree), Some(&mut opts))?
        };

        let mut lines = Vec::new();

        diff.print(git2::DiffFormat::Patch, |_delta, _hunk, line| {
            let origin = line.origin();
            let content = String::from_utf8_lossy(line.content()).to_string();

            let line_type = match origin {
                '+' => DiffLineType::Added,
                '-' => DiffLineType::Deleted,
                ' ' => DiffLineType::Context,
                '@' => DiffLineType::Hunk,
                _ => DiffLineType::Context,
            };

            lines.push(DiffLine {
                line_type,
                content: content.trim_end_matches('\n').to_string(),
                old_line_no: line.old_lineno(),
                new_line_no: line.new_lineno(),
            });

            true
        })?;

        Ok(lines)
    }

    fn get_tree_for_ref(&self, refname: &str) -> Result<git2::Tree<'_>> {
        // Try as branch first
        let reference = self
            .repo
            .find_branch(refname, git2::BranchType::Local)
            .map(|b| b.into_reference())
            .or_else(|_| self.repo.find_reference(refname))
            .or_else(|_| self.repo.find_reference(&format!("refs/heads/{}", refname)))
            .context(format!("Could not find reference: {}", refname))?;

        let commit = reference.peel_to_commit()?;
        let tree = commit.tree()?;
        Ok(tree)
    }
}

/// Type of a diff line
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiffLineType {
    Added,
    Deleted,
    Context,
    Hunk,
}

/// A single line in a diff
#[derive(Debug, Clone)]
pub struct DiffLine {
    pub line_type: DiffLineType,
    pub content: String,
    pub old_line_no: Option<u32>,
    pub new_line_no: Option<u32>,
}

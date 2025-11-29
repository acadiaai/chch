#![allow(dead_code)]

use crate::git::{ChangedFile, FileStatus};

/// A node in the file tree (either a directory or a file)
#[derive(Debug, Clone)]
pub struct TreeNode {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub expanded: bool,
    pub status: Option<FileStatus>,
    pub children: Vec<TreeNode>,
    pub depth: usize,
}

impl TreeNode {
    fn new_dir(name: &str, path: &str, depth: usize) -> Self {
        Self {
            name: name.to_string(),
            path: path.to_string(),
            is_dir: true,
            expanded: true, // Start expanded
            status: None,
            children: Vec::new(),
            depth,
        }
    }

    fn new_file(name: &str, path: &str, status: FileStatus, depth: usize) -> Self {
        Self {
            name: name.to_string(),
            path: path.to_string(),
            is_dir: false,
            expanded: false,
            status: Some(status),
            children: Vec::new(),
            depth,
        }
    }
}

/// A flattened view of the tree for rendering
#[derive(Debug, Clone)]
pub struct FlatTreeItem {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub expanded: bool,
    pub status: Option<FileStatus>,
    pub depth: usize,
    pub is_last: bool,             // Is this the last sibling at this level?
    pub parent_is_last: Vec<bool>, // For drawing tree guides
}

/// Build a tree from a list of changed files
pub fn build_tree(files: &[ChangedFile]) -> Vec<TreeNode> {
    let mut root: Vec<TreeNode> = Vec::new();

    for file in files {
        let parts: Vec<&str> = file.path.split('/').collect();
        insert_path(&mut root, &parts, &file.path, file.status, 0);
    }

    // Sort: directories first, then alphabetically
    sort_tree(&mut root);

    root
}

fn insert_path(
    nodes: &mut Vec<TreeNode>,
    parts: &[&str],
    full_path: &str,
    status: FileStatus,
    depth: usize,
) {
    if parts.is_empty() {
        return;
    }

    let name = parts[0];
    let is_file = parts.len() == 1;

    // Find or create the node
    let node_idx = nodes.iter().position(|n| n.name == name);

    if is_file {
        // It's a file - add it
        if node_idx.is_none() {
            nodes.push(TreeNode::new_file(name, full_path, status, depth));
        }
    } else {
        // It's a directory
        let idx = if let Some(idx) = node_idx {
            idx
        } else {
            let dir_path = parts[..1].join("/");
            nodes.push(TreeNode::new_dir(name, &dir_path, depth));
            nodes.len() - 1
        };

        insert_path(
            &mut nodes[idx].children,
            &parts[1..],
            full_path,
            status,
            depth + 1,
        );
    }
}

fn sort_tree(nodes: &mut [TreeNode]) {
    nodes.sort_by(|a, b| {
        // Directories first
        match (a.is_dir, b.is_dir) {
            (true, false) => std::cmp::Ordering::Less,
            (false, true) => std::cmp::Ordering::Greater,
            _ => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
        }
    });

    for node in nodes.iter_mut() {
        if node.is_dir {
            sort_tree(&mut node.children);
        }
    }
}

/// Flatten the tree for display, respecting expanded state
pub fn flatten_tree(nodes: &[TreeNode]) -> Vec<FlatTreeItem> {
    let mut items = Vec::new();
    flatten_recursive(nodes, &mut items, &[]);
    items
}

fn flatten_recursive(nodes: &[TreeNode], items: &mut Vec<FlatTreeItem>, parent_is_last: &[bool]) {
    let len = nodes.len();

    for (i, node) in nodes.iter().enumerate() {
        let is_last = i == len - 1;

        items.push(FlatTreeItem {
            name: node.name.clone(),
            path: node.path.clone(),
            is_dir: node.is_dir,
            expanded: node.expanded,
            status: node.status,
            depth: node.depth,
            is_last,
            parent_is_last: parent_is_last.to_vec(),
        });

        if node.is_dir && node.expanded {
            let mut new_parent_is_last = parent_is_last.to_vec();
            new_parent_is_last.push(is_last);
            flatten_recursive(&node.children, items, &new_parent_is_last);
        }
    }
}

/// Toggle expand/collapse for a directory at the given index
pub fn toggle_node(nodes: &mut [TreeNode], flat_idx: usize) -> bool {
    let mut current_idx = 0;
    toggle_recursive(nodes, flat_idx, &mut current_idx)
}

fn toggle_recursive(nodes: &mut [TreeNode], target_idx: usize, current_idx: &mut usize) -> bool {
    for node in nodes.iter_mut() {
        if *current_idx == target_idx {
            if node.is_dir {
                node.expanded = !node.expanded;
                return true;
            }
            return false;
        }
        *current_idx += 1;

        if node.is_dir
            && node.expanded
            && toggle_recursive(&mut node.children, target_idx, current_idx)
        {
            return true;
        }
    }
    false
}

/// Get the file path at a given flat index (for loading diff)
pub fn get_file_path(nodes: &[TreeNode], flat_idx: usize) -> Option<String> {
    let items = flatten_tree(nodes);
    items.get(flat_idx).map(|item| item.path.clone())
}

/// Check if item at index is a file (not a directory)
pub fn is_file(nodes: &[TreeNode], flat_idx: usize) -> bool {
    let items = flatten_tree(nodes);
    items
        .get(flat_idx)
        .map(|item| !item.is_dir)
        .unwrap_or(false)
}

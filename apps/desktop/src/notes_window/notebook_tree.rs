//! The notebooks as a tree, worked out from the flat list the store gives
//! (by name): which rows the sidebar shows, what a notebook holds, where a
//! notebook may go. Pure, so it is tested without a window.

use std::collections::{HashMap, HashSet};

use cast_storage::StoredNotebook;


/// A notebook as the sidebar lists it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TreeRow {
    pub id: i64,
    pub depth: usize,
    pub has_children: bool,
}

fn children_of(notebooks: &[StoredNotebook]) -> HashMap<Option<i64>, Vec<&StoredNotebook>> {
    let mut children: HashMap<Option<i64>, Vec<&StoredNotebook>> = HashMap::new();
    for notebook in notebooks {
        children.entry(notebook.parent_id).or_default().push(notebook);
    }
    children
}

fn walk(
    children: &HashMap<Option<i64>, Vec<&StoredNotebook>>,
    parent: Option<i64>,
    depth: usize,
    open: &dyn Fn(i64) -> bool,
    rows: &mut Vec<TreeRow>,
) {
    for notebook in children.get(&parent).into_iter().flatten() {
        let has_children = children.contains_key(&Some(notebook.id));
        rows.push(TreeRow { id: notebook.id, depth, has_children });
        if has_children && open(notebook.id) {
            walk(children, Some(notebook.id), depth + 1, open, rows);
        }
    }
}

/// The rows in order, below only the notebooks in `expanded`.
pub fn flatten(notebooks: &[StoredNotebook], expanded: &HashSet<i64>) -> Vec<TreeRow> {
    let mut rows = Vec::new();
    walk(&children_of(notebooks), None, 0, &|id| expanded.contains(&id), &mut rows);
    rows
}

/// Every row, as a picker shows the tree.
pub fn flatten_all(notebooks: &[StoredNotebook]) -> Vec<TreeRow> {
    let mut rows = Vec::new();
    walk(&children_of(notebooks), None, 0, &|_| true, &mut rows);
    rows
}

/// `id` and everything below it.
pub fn subtree(notebooks: &[StoredNotebook], id: i64) -> HashSet<i64> {
    let children = children_of(notebooks);
    let mut found = HashSet::from([id]);
    let mut pending = vec![id];
    while let Some(next) = pending.pop() {
        for child in children.get(&Some(next)).into_iter().flatten() {
            if found.insert(child.id) {
                pending.push(child.id);
            }
        }
    }
    found
}

/// The notebooks above `id`, nearest first (it stops if the data loops).
pub fn ancestors(notebooks: &[StoredNotebook], id: i64) -> Vec<i64> {
    let parent_of =
        |id: i64| notebooks.iter().find(|notebook| notebook.id == id).and_then(|notebook| notebook.parent_id);
    let mut found = Vec::new();
    let mut at = parent_of(id);
    while let Some(parent) = at.filter(|parent| !found.contains(parent) && *parent != id) {
        found.push(parent);
        at = parent_of(parent);
    }
    found
}

/// Whether `id` may go under `parent` (`None`: the top): not into itself or
/// anything below it. The store refuses too.
pub fn can_move(notebooks: &[StoredNotebook], id: i64, parent: Option<i64>) -> bool {
    parent.is_none_or(|parent| !subtree(notebooks, id).contains(&parent))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn notebook(id: i64, name: &str, parent_id: Option<i64>) -> StoredNotebook {
        StoredNotebook { id, name: name.into(), parent_id, icon: None }
    }

    /// Travel(1) > Japan(2) > Kyoto(3); Travel > Maps(4); Work(5).
    fn sample() -> Vec<StoredNotebook> {
        vec![
            notebook(2, "Japan", Some(1)),
            notebook(3, "Kyoto", Some(2)),
            notebook(4, "Maps", Some(1)),
            notebook(1, "Travel", None),
            notebook(5, "Work", None),
        ]
    }

    fn shown(rows: &[TreeRow]) -> Vec<(i64, usize, bool)> {
        rows.iter().map(|row| (row.id, row.depth, row.has_children)).collect()
    }

    #[test]
    fn collapsed_shows_the_top_level_only() {
        let rows = flatten(&sample(), &HashSet::new());
        assert_eq!(shown(&rows), [(1, 0, true), (5, 0, false)]);
    }

    #[test]
    fn expanding_opens_just_that_branch() {
        let rows = flatten(&sample(), &HashSet::from([1]));
        assert_eq!(shown(&rows), [(1, 0, true), (2, 1, true), (4, 1, false), (5, 0, false)]);
        // An open child under a closed parent stays hidden.
        assert_eq!(flatten(&sample(), &HashSet::from([2])).len(), 2);
        assert_eq!(flatten_all(&sample()).len(), 5);
    }

    #[test]
    fn subtree_and_ancestors() {
        assert_eq!(subtree(&sample(), 1), HashSet::from([1, 2, 3, 4]));
        assert_eq!(subtree(&sample(), 5), HashSet::from([5]));
        assert_eq!(ancestors(&sample(), 3), [2, 1]);
        assert!(ancestors(&sample(), 1).is_empty());
    }

    #[test]
    fn a_notebook_cannot_go_into_itself_or_below() {
        let notebooks = sample();
        assert!(!can_move(&notebooks, 1, Some(1)));
        assert!(!can_move(&notebooks, 1, Some(3)));
        assert!(can_move(&notebooks, 3, Some(5)));
        assert!(can_move(&notebooks, 3, None));
        assert!(can_move(&notebooks, 2, Some(1)));
    }

    #[test]
    fn looped_data_does_not_hang() {
        let looped = vec![notebook(1, "A", Some(2)), notebook(2, "B", Some(1))];
        assert_eq!(ancestors(&looped, 1), [2]);
        assert_eq!(subtree(&looped, 1), HashSet::from([1, 2]));
    }
}

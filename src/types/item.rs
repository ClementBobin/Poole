/// An issue or a discussion in a list.
#[derive(Clone, Debug)]
pub struct Item { pub repo: String, pub number: u64, pub title: String, pub updated: String, pub url: String }

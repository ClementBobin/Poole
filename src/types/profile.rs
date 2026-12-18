/// A GitHub organisation plus the OAuth app used to sign in to it.
#[derive(Clone, Debug, PartialEq)]
pub struct Profile { pub slug: String, pub label: String, pub org: String, pub client_id: String, pub builtin: bool }

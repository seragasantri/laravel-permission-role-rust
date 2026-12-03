use crate::{Permission, Role};

/// One or more role or permission names: a `&str`, a `String`, a `&Role`, or an array, `Vec`, or
/// slice of names or models.
pub trait IntoNames {
    fn into_names(self) -> Vec<String>;
}

impl IntoNames for &str {
    fn into_names(self) -> Vec<String> {
        vec![self.to_owned()]
    }
}

impl IntoNames for String {
    fn into_names(self) -> Vec<String> {
        vec![self]
    }
}

impl IntoNames for &String {
    fn into_names(self) -> Vec<String> {
        vec![self.clone()]
    }
}

impl IntoNames for &Role {
    fn into_names(self) -> Vec<String> {
        vec![self.name.clone()]
    }
}

impl IntoNames for &Permission {
    fn into_names(self) -> Vec<String> {
        vec![self.name.clone()]
    }
}

impl<T: AsRef<str>, const N: usize> IntoNames for [T; N] {
    fn into_names(self) -> Vec<String> {
        collect(&self)
    }
}

impl<T: AsRef<str>> IntoNames for Vec<T> {
    fn into_names(self) -> Vec<String> {
        collect(&self)
    }
}

impl<T: AsRef<str>> IntoNames for &Vec<T> {
    fn into_names(self) -> Vec<String> {
        collect(self)
    }
}

impl<T: AsRef<str>> IntoNames for &[T] {
    fn into_names(self) -> Vec<String> {
        collect(self)
    }
}

fn collect<T: AsRef<str>>(names: &[T]) -> Vec<String> {
    let mut names: Vec<String> = names.iter().map(|name| name.as_ref().to_owned()).collect();
    names.sort();
    names.dedup();
    names
}

mod catalog;
mod loading;

pub(crate) use catalog::{FontChoice, discover};
pub(crate) use loading::{LoadedFont, load_choice, restore};

#[cfg(test)]
mod tests;

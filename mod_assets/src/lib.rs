mod convert;
mod recipe;

pub use convert::{Outcome, install};
pub use recipe::{Compose, Copy, Download, Lang, Part, RECIPE_FILE, Recipe, Rule, Slice};

pub fn inputDir(mods: &std::path::Path, modId: &str) -> std::path::PathBuf { mods.join(format!("{modId}_assets")) }

// verifier-cli/src/input.rs

use globset::{Glob, GlobSet, GlobSetBuilder};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::{DirEntry, WalkDir};

use crate::cli::STDIN;

/// The files to check, and any input that couldn't be opened.
#[derive(Debug, Default)]
pub struct Inputs
{
    pub files: Vec<PathBuf>,
    pub errors: Vec<String>,
}

pub struct InputOptions<'a>
{
    pub recursive: bool,
    pub matcher: Option<&'a GlobSet>,

    /// Folders holding copies from an earlier --sort-to run, which are not scanned again.
    pub skipped_dirs: &'a [PathBuf],
}

pub fn build_glob_matcher(glob: Option<&str>) -> Result<Option<GlobSet>, String>
{
    let Some(patterns) = glob else
    {
        return Ok(None);
    };

    let mut builder = GlobSetBuilder::new();

    for pattern in split_patterns(patterns)
    {
        builder.add(Glob::new(pattern).map_err(|e| e.to_string())?);
    }

    let set = builder.build().map_err(|e| e.to_string())?;
    Ok(Some(set))
}

/// Splits on commas, except inside braces: `*.gif,*.{jpg,png}` is two patterns.
fn split_patterns(patterns: &str) -> Vec<&str>
{
    let mut depth = 0;

    patterns.split(|c|
    {
        match c
        {
            '{' => depth += 1,
            '}' => depth -= 1,
            _ => {}
        }
        c == ',' && depth == 0
    })
    .map(str::trim)
    .filter(|pattern| !pattern.is_empty())
    .collect()
}

/// Files keep the order of the arguments; a directory's files are sorted by path.
pub fn collect_inputs(inputs: &[PathBuf], options: &InputOptions) -> Inputs
{
    let mut collected = Inputs::default();

    for input in inputs
    {
        collect_input(input, options, &mut collected);
    }

    let mut seen = HashSet::new();
    collected.files.retain(|file| seen.insert(file.clone()));
    collected
}

fn collect_input(input: &Path, options: &InputOptions, collected: &mut Inputs)
{
    if input == Path::new(STDIN)
    {
        collected.files.push(input.to_path_buf());
        return;
    }

    match fs::metadata(input)
    {
        Err(e) => collected.errors.push(format!("{}: {}", input.display(), e)),
        Ok(meta) if meta.is_dir() => collect_directory(input, options, collected),

        // A file named directly is always checked, whatever its extension.
        Ok(_) if matches_glob(input, input, options.matcher) => collected.files.push(input.to_path_buf()),
        Ok(_) => {}
    }
}

fn collect_directory(dir: &Path, options: &InputOptions, collected: &mut Inputs)
{
    let max_depth = if options.recursive { usize::MAX } else { 1 };
    let entries = WalkDir::new(dir)
        .max_depth(max_depth)
        .sort_by_file_name()
        .into_iter()
        .filter_entry(|entry| entry.depth() == 0 || !is_skipped(entry, options.skipped_dirs));

    let mut files = Vec::new();

    for entry in entries
    {
        match entry
        {
            Err(e) => collected.errors.push(e.to_string()),
            Ok(entry) =>
            {
                let path = entry.path();

                if entry.file_type().is_file() && has_supported_extension(path) && matches_glob(path, dir, options.matcher)
                {
                    files.push(path.to_path_buf());
                }
            }
        }
    }

    files.sort();
    collected.files.append(&mut files);
}

fn is_skipped(entry: &DirEntry, skipped_dirs: &[PathBuf]) -> bool
{
    !skipped_dirs.is_empty()
        && entry.file_type().is_dir()
        && fs::canonicalize(entry.path()).is_ok_and(|path| skipped_dirs.contains(&path))
}

/// Matches the file name, the path inside the scanned directory, or the path as given.
fn matches_glob(path: &Path, base: &Path, matcher: Option<&GlobSet>) -> bool
{
    let Some(matcher) = matcher else
    {
        return true;
    };

    path.file_name().is_some_and(|name| matcher.is_match(name))
        || path.strip_prefix(base).is_ok_and(|relative| matcher.is_match(relative))
        || matcher.is_match(path)
}

fn has_supported_extension(path: &Path) -> bool
{
    let Some(ext) = path.extension().and_then(|e| e.to_str()) else
    {
        return false;
    };

    matches!(
        ext.to_ascii_lowercase().as_str(),
        "jpg" | "jpeg" | "png" | "webp" | "gif" | "tif" | "tiff" | "wav" | "pdf"
    )
}

#[cfg(test)]
mod tests
{
    use super::*;

    #[test]
    fn commas_inside_braces_do_not_split_a_pattern()
    {
        assert_eq!(split_patterns("*.gif, **/*.{jpg,png}"), ["*.gif", "**/*.{jpg,png}"]);
        assert_eq!(split_patterns(" , *.jpg,"), ["*.jpg"]);
    }

    #[test]
    fn globs_match_names_and_paths_inside_the_directory()
    {
        let matches = |glob: &str| matches_glob(
            Path::new("/media/press/cat-1.jpg"),
            Path::new("/media"),
            build_glob_matcher(Some(glob)).unwrap().as_ref(),
        );

        assert!(matches("cat*.jpg"));
        assert!(matches("press/*.{jpg,png}"));
        assert!(matches("**/*.jpg"));
        assert!(!matches("dog*.jpg"));
    }
}

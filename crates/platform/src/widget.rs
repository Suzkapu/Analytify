//! The folder that the widget on the home screen is drawn from. The app fills it, and the widget reads
//! it at any time, also while the app is closed.

use std::{
    fs, io,
    path::{Path, PathBuf},
};

/// Describes what the widget shows. Everything else in the folder is a picture for it.
const CONTENT: &str = "widget.json";

pub struct Folder(PathBuf);

impl Folder {
    pub fn new(app: &Path) -> Self {
        Self(app.join("widget"))
    }

    /// The pictures that are here already.
    pub fn pictures(&self) -> Vec<String> {
        let files = fs::read_dir(&self.0).into_iter().flatten().flatten();
        let names = files.filter_map(|file| file.file_name().into_string().ok());
        let mut names: Vec<_> = names.filter(|name| is_picture(name)).collect();
        names.sort();
        names
    }

    /// Replaces what the widget shows. Of the pictures only the ones in `keep` stay. The widget can
    /// be drawn at any moment, so its pictures arrive before the text that names them and leave after.
    pub fn fill(
        &self,
        content: &str,
        pictures: &[(String, Vec<u8>)],
        keep: &[String],
    ) -> io::Result<()> {
        if !pictures.iter().all(|(name, _)| is_picture(name)) {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        fs::create_dir_all(&self.0)?;
        for (name, bytes) in pictures {
            self.replace(name, bytes)?;
        }
        self.replace(CONTENT, content.as_bytes())?;
        for old in self.pictures().iter().filter(|name| !keep.contains(name)) {
            fs::remove_file(self.0.join(old))?;
        }
        Ok(())
    }

    /// In one step, so that nobody ever reads half of it.
    fn replace(&self, name: &str, bytes: &[u8]) -> io::Result<()> {
        let draft = self.0.join(format!("{name}.new"));
        fs::write(&draft, bytes)?;
        fs::rename(draft, self.0.join(name))
    }

    /// Deletes everything.
    pub fn empty(&self) -> io::Result<()> {
        match fs::remove_dir_all(&self.0) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
            _ => Ok(()),
        }
    }
}

/// Names of pictures have no dot and no slash, so they can't lead anywhere else.
fn is_picture(name: &str) -> bool {
    let fits = |c: char| c.is_ascii_alphanumeric() || c == '-';
    !name.is_empty() && name.chars().all(fits)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Place(PathBuf);

    impl Place {
        fn new(name: &str) -> Self {
            let name = format!("analytify-widget-{name}-{}", std::process::id());
            let place = std::env::temp_dir().join(name);
            let _ = fs::remove_dir_all(&place);
            Self(place)
        }

        fn read(&self, name: &str) -> Option<String> {
            fs::read_to_string(self.0.join("widget").join(name)).ok()
        }
    }

    impl Drop for Place {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn picture(name: &str, text: &str) -> (String, Vec<u8>) {
        (name.into(), text.into())
    }

    #[test]
    fn only_the_pictures_in_use_stay() {
        let place = Place::new("stay");
        let folder = Folder::new(&place.0);
        assert!(folder.pictures().is_empty());
        let new = [picture("a", "1"), picture("b", "2")];
        folder.fill("one", &new, &["a".into(), "b".into()]).unwrap();
        assert_eq!(place.read(CONTENT).as_deref(), Some("one"));
        assert_eq!(folder.pictures(), ["a", "b"]);
        // The second one is still there and needs no new copy.
        let new = [picture("c", "3")];
        folder.fill("two", &new, &["b".into(), "c".into()]).unwrap();
        assert_eq!(place.read(CONTENT).as_deref(), Some("two"));
        assert_eq!(folder.pictures(), ["b", "c"]);
        assert_eq!(place.read("b").as_deref(), Some("2"));
    }

    #[test]
    fn nothing_stays_after_signing_out() {
        let place = Place::new("empty");
        let folder = Folder::new(&place.0);
        // Someone who never had a widget.
        folder.empty().unwrap();
        folder
            .fill("one", &[picture("a", "1")], &["a".into()])
            .unwrap();
        assert!(place.read(CONTENT).is_some() && place.read("a").is_some());
        folder.empty().unwrap();
        assert_eq!(place.read(CONTENT), None);
        assert_eq!(place.read("a"), None);
    }

    #[test]
    fn a_picture_can_not_be_saved_anywhere_else() {
        let place = Place::new("outside");
        let folder = Folder::new(&place.0);
        for name in ["../settings.json", "/tmp/x", "a/b", "", "..", CONTENT] {
            let result = folder.fill("one", &[picture(name, "1")], &[]);
            assert!(result.is_err(), "{name}");
        }
        assert_eq!(place.read(CONTENT), None);
        assert!(!place.0.join("settings.json").exists());
    }

    #[test]
    fn a_full_device_leaves_the_widget_as_it_was() {
        let place = Place::new("full");
        let folder = Folder::new(&place.0);
        folder
            .fill("one", &[picture("a", "1")], &["a".into()])
            .unwrap();
        // A folder in the way makes writing fail.
        fs::create_dir(place.0.join("widget").join("b.new")).unwrap();
        assert!(
            folder
                .fill("two", &[picture("b", "2")], &["b".into()])
                .is_err()
        );
        assert_eq!(place.read(CONTENT).as_deref(), Some("one"));
        assert_eq!(place.read("a").as_deref(), Some("1"));
    }
}

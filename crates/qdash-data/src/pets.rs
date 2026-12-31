//! What a signed-in person keeps on the home page: a zodiac pet, that is a
//! con giáp and a name. Nothing else is stored: no birth year, no e-mail.
//!
//! One file per person, `<data_dir>/accounts/<sub>.json`, where `sub` is the
//! person's id at the sign-in service. A copy of the folder is made once a
//! day under `<data_dir>/accounts-copy/<yyyy-mm-dd>/`; the newest
//! [`COPIES`] stay. [`Pets::remove`] deletes the person's file and its
//! copies. Log lines never hold an id or a name.
//!
//! Every call blocks on the disk: from async code use `spawn_blocking`.

use std::fs;
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use qplat_astro::canchi::Branch;
use serde::{Deserialize, Serialize};

/// Format version of a file.
pub const SCHEMA: u32 = 1;
/// How many daily copies are kept.
pub const COPIES: usize = 7;
/// The longest pet name, in characters.
pub const NAME_MAX: usize = 24;
/// The folder of a daily copy that is not finished yet.
const UNFINISHED: &str = "new.tmp";

/// A person's pet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pet {
    /// `Branch::key`: `ty` … `hoi`.
    pub sign: String,
    /// Empty: not named yet.
    #[serde(default)]
    pub name: String,
}

impl Pet {
    /// The pet with a trimmed name, or `None` for an unknown sign or a name
    /// that is too long or holds a control character.
    pub fn checked(self) -> Option<Self> {
        let name = self.name.trim().to_owned();
        let ok = Branch::ALL.iter().any(|b| b.key() == self.sign)
            && name.chars().count() <= NAME_MAX
            && !name.chars().any(char::is_control);
        ok.then_some(Self {
            sign: self.sign,
            name,
        })
    }
}

#[derive(Serialize, Deserialize)]
struct File {
    schema: u32,
    pet: Pet,
}

/// The folder of the pets. One lock for all of it: a file is one small write,
/// and a copy or a removal must not meet a half-done write.
#[derive(Debug)]
pub struct Pets {
    live: PathBuf,
    copies: PathBuf,
    lock: Mutex<()>,
}

impl Pets {
    /// Under `data_dir`; the folders are made on first use.
    pub fn new(data_dir: &Path) -> Self {
        Self {
            live: data_dir.join("accounts"),
            copies: data_dir.join("accounts-copy"),
            lock: Mutex::default(),
        }
    }

    fn locked(&self) -> MutexGuard<'_, ()> {
        self.lock.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// The pet of `sub`, `None` when there is none.
    pub fn load(&self, sub: &str) -> io::Result<Option<Pet>> {
        let name = file_name(sub)?;
        let _guard = self.locked();
        let bytes = match fs::read(self.live.join(name)) {
            Ok(b) => b,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e),
        };
        let file: File = serde_json::from_slice(&bytes).map_err(io::Error::other)?;
        if file.schema != SCHEMA {
            return Err(io::Error::other("another schema"));
        }
        Ok(Some(file.pet))
    }

    /// Writes the pet of `sub`; on return it is on the disk.
    pub fn save(&self, sub: &str, pet: Pet) -> io::Result<()> {
        let name = file_name(sub)?;
        let bytes = serde_json::to_vec(&File {
            schema: SCHEMA,
            pet,
        })
        .map_err(io::Error::other)?;
        let _guard = self.locked();
        make_dir(&self.live)?;
        let tmp = self.live.join(unfinished(&name));
        let result =
            write_private(&tmp, &bytes).and_then(|()| fs::rename(&tmp, self.live.join(&name)));
        if result.is_err() {
            let _ = fs::remove_file(&tmp);
        }
        result
    }

    /// Deletes everything kept for `sub`: the daily copies and what a write or
    /// a copy cut short left behind included.
    pub fn remove(&self, sub: &str) -> io::Result<()> {
        let name = file_name(sub)?;
        let _guard = self.locked();
        gone(fs::remove_file(self.live.join(&name)))?;
        gone(fs::remove_file(self.live.join(unfinished(&name))))?;
        gone(fs::remove_file(self.copies.join(UNFINISHED).join(&name)))?;
        for day in days(&self.copies)? {
            gone(fs::remove_file(self.copies.join(day).join(&name)))?;
        }
        Ok(())
    }

    /// Makes the copy of `day` (`yyyy-mm-dd`) unless it exists or there is
    /// nothing to copy, then drops all but the newest [`COPIES`]. Returns
    /// whether it made one.
    pub fn copy(&self, day: &str) -> io::Result<bool> {
        let _guard = self.locked();
        let target = self.copies.join(day);
        let files = match fs::read_dir(&self.live) {
            Ok(d) => d.collect::<io::Result<Vec<_>>>()?,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(false),
            Err(e) => return Err(e),
        };
        if target.exists() || files.is_empty() {
            return Ok(false);
        }
        make_dir(&self.copies)?;
        // a copy cut short by a stop is started again
        let tmp = self.copies.join(UNFINISHED);
        gone(fs::remove_dir_all(&tmp))?;
        make_dir(&tmp)?;
        for file in files {
            let path = file.path();
            if path.extension().is_some_and(|e| e == "json") {
                write_private(&tmp.join(file.file_name()), &fs::read(path)?)?;
            }
        }
        fs::rename(&tmp, &target)?;
        let mut kept = days(&self.copies)?;
        kept.sort_unstable();
        for old in kept.iter().rev().skip(COPIES) {
            fs::remove_dir_all(self.copies.join(old))?;
        }
        Ok(true)
    }
}

/// The names of the finished copies.
fn days(copies: &Path) -> io::Result<Vec<String>> {
    let entries = match fs::read_dir(copies) {
        Ok(d) => d,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e),
    };
    let mut out = Vec::new();
    for entry in entries {
        let name = entry?.file_name().to_string_lossy().into_owned();
        if name.len() == 10 && name.bytes().all(|b| b.is_ascii_digit() || b == b'-') {
            out.push(name);
        }
    }
    Ok(out)
}

/// The file of a person. The id comes from the sign-in service, but it still
/// has to be a plain name before it becomes a path.
fn file_name(sub: &str) -> io::Result<String> {
    let plain = (1..=128).contains(&sub.len())
        && sub
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
    if plain {
        Ok(format!("{sub}.json"))
    } else {
        Err(io::Error::new(
            ErrorKind::InvalidInput,
            "not a plain person id",
        ))
    }
}

/// The name of the file `name` while it is being written.
fn unfinished(name: &str) -> String {
    format!("{name}.tmp")
}

/// "Already gone" is what a removal wants.
fn gone(result: io::Result<()>) -> io::Result<()> {
    match result {
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
        other => other,
    }
}

/// A folder only the service user can open.
fn make_dir(dir: &Path) -> io::Result<()> {
    let mut builder = fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder.create(dir)
}

/// A file only the service user can read, flushed to the disk.
fn write_private(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut options = fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let mut file = options.open(path)?;
    file.write_all(bytes)?;
    file.sync_all()
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Dir(PathBuf);

    impl Dir {
        fn new(name: &str) -> Self {
            let dir =
                std::env::temp_dir().join(format!("qdash-pets-{}-{name}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            Self(dir)
        }
    }

    impl Drop for Dir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn pet(sign: &str, name: &str) -> Pet {
        Pet {
            sign: sign.to_owned(),
            name: name.to_owned(),
        }
    }

    #[test]
    fn each_person_has_their_own_pet() {
        let dir = Dir::new("own");
        let pets = Pets::new(&dir.0);
        assert_eq!(pets.load("an").unwrap(), None);
        pets.save("an", pet("ngo", "Bống")).unwrap();
        pets.save("binh", pet("mui", "")).unwrap();
        pets.save("an", pet("ti", "Bống")).unwrap();
        assert_eq!(pets.load("an").unwrap(), Some(pet("ti", "Bống")));
        assert_eq!(pets.load("binh").unwrap(), Some(pet("mui", "")));
        // a restart reads the same files
        assert_eq!(
            Pets::new(&dir.0).load("an").unwrap(),
            Some(pet("ti", "Bống"))
        );
    }

    #[test]
    fn an_id_never_leaves_the_folder() {
        let dir = Dir::new("path");
        let pets = Pets::new(&dir.0);
        let long = "a".repeat(129);
        for bad in ["", "..", "../x", "a/b", "a.b", "a\0", "é", &long] {
            assert!(pets.save(bad, pet("ngo", "")).is_err(), "{bad:?}");
            assert!(pets.load(bad).is_err(), "{bad:?}");
            assert!(pets.remove(bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn a_pet_is_checked() {
        assert_eq!(pet("ngo", " Bống ").checked(), Some(pet("ngo", "Bống")));
        assert_eq!(pet("ngo", "").checked(), Some(pet("ngo", "")));
        assert_eq!(pet("ngựa", "").checked(), None);
        assert_eq!(pet("ngo", "a\nb").checked(), None);
        assert!(pet("ngo", &"ố".repeat(NAME_MAX)).checked().is_some());
        assert!(pet("ngo", &"ố".repeat(NAME_MAX + 1)).checked().is_none());
    }

    #[test]
    fn one_copy_a_day_and_the_newest_seven_stay() {
        let dir = Dir::new("copy");
        let pets = Pets::new(&dir.0);
        assert!(!pets.copy("2026-12-30").unwrap(), "nothing to copy");
        pets.save("an", pet("ngo", "")).unwrap();
        for day in 1..=9 {
            let day = format!("2027-01-0{day}");
            assert!(pets.copy(&day).unwrap());
            assert!(!pets.copy(&day).unwrap(), "once a day");
        }
        let mut left = days(&pets.copies).unwrap();
        left.sort_unstable();
        assert_eq!(left.len(), COPIES);
        assert_eq!(left[0], "2027-01-03");
        assert!(pets.copies.join("2027-01-09/an.json").is_file());
    }

    #[test]
    fn removing_takes_the_copies_too() {
        let dir = Dir::new("remove");
        let pets = Pets::new(&dir.0);
        pets.save("an", pet("ngo", "")).unwrap();
        pets.save("binh", pet("mui", "")).unwrap();
        pets.copy("2027-01-01").unwrap();
        pets.copy("2027-01-02").unwrap();
        pets.remove("an").unwrap();
        pets.remove("an").unwrap(); // twice is fine
        assert_eq!(pets.load("an").unwrap(), None);
        for day in ["2027-01-01", "2027-01-02"] {
            assert!(!pets.copies.join(day).join("an.json").exists());
            assert!(pets.copies.join(day).join("binh.json").is_file());
        }
    }

    /// A stop or a full disk can leave a write or a copy half done.
    #[test]
    fn removing_takes_unfinished_files_too() {
        let dir = Dir::new("unfinished");
        let pets = Pets::new(&dir.0);
        pets.save("an", pet("ngo", "")).unwrap();
        let write = pets.live.join("an.json.tmp");
        let copy = pets.copies.join("new.tmp");
        fs::create_dir_all(&copy).unwrap();
        for left in [&write, &copy.join("an.json"), &copy.join("binh.json")] {
            fs::write(left, "{}").unwrap();
        }
        pets.remove("an").unwrap();
        assert!(!write.exists());
        assert!(!copy.join("an.json").exists());
        assert!(copy.join("binh.json").is_file(), "somebody else's");
    }

    #[cfg(unix)]
    #[test]
    fn only_the_service_user_can_read_them() {
        use std::os::unix::fs::PermissionsExt;
        let dir = Dir::new("mode");
        let pets = Pets::new(&dir.0);
        pets.save("an", pet("ngo", "")).unwrap();
        pets.copy("2027-01-01").unwrap();
        let mode = |p: PathBuf| fs::metadata(p).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode(pets.live.clone()), 0o700);
        assert_eq!(mode(pets.live.join("an.json")), 0o600);
        assert_eq!(mode(pets.copies.join("2027-01-01")), 0o700);
        assert_eq!(mode(pets.copies.join("2027-01-01/an.json")), 0o600);
    }
}

use std::{collections::BTreeSet, ffi::OsStr};

use lofty::{file::TaggedFileExt, probe::Probe};
use serde::{Deserialize, Serialize};
use walkdir::WalkDir;
use xxhash_rust::xxh3::xxh3_128;

#[derive(Serialize, Deserialize)]
struct MusicInfo<'a> {
    pub artist: &'a str,
    pub album: &'a str,
    pub title: &'a str,
    pub track_number: &'a str,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut bt = BTreeSet::new();
    for entry in WalkDir::new(r"") {
        let entry = entry?;
        if entry.path().is_dir() {
            continue;
        }
        if entry.path().extension().and_then(OsStr::to_str) != Some("flac") {
            continue;
        }
        println!("路径: {}", entry.path().display());
        let tagged_file = Probe::open(entry.path())?.guess_file_type()?.read()?;
        let tag = match tagged_file.primary_tag() {
            Some(tag) => tag,
            None => {
                continue;
            }
        };
        let tag_item = match tag.get(lofty::tag::ItemKey::TrackArtist) {
            Some(t) => t,
            None => continue,
        };
        let artist = match tag_item.value().text() {
            Some(x) => x,
            None => continue,
        };
        let tag_item = match tag.get(lofty::tag::ItemKey::AlbumTitle) {
            Some(t) => t,
            None => continue,
        };
        let album = match tag_item.value().text() {
            Some(x) => x,
            None => continue,
        };
        let tag_item = match tag.get(lofty::tag::ItemKey::TrackTitle) {
            Some(t) => t,
            None => continue,
        };
        let title = match tag_item.value().text() {
            Some(x) => x,
            None => continue,
        };
        let tag_item = match tag.get(lofty::tag::ItemKey::TrackNumber) {
            Some(t) => t,
            None => continue,
        };
        let track_number = match tag_item.value().text() {
            Some(x) => x,
            None => continue,
        };
        let music_info = MusicInfo {
            artist,
            album,
            title,
            track_number,
        };
        let json = serde_json::to_string(&music_info)?;
        println!("{}", json);
        let hash_128: u128 = xxh3_128(json.as_bytes());
        println!("{:0>32X}", hash_128);
        if !bt.insert(hash_128) {
            println!("conflict")
        }
    }
    Ok(())
}

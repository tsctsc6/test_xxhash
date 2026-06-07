use std::{collections::BTreeSet, ffi::OsStr};

use lofty::{
    file::{AudioFile, TaggedFileExt},
    probe::Probe,
};
use serde::{Deserialize, Serialize};
use walkdir::WalkDir;
use xxhash_rust::xxh3::xxh3_128;

#[derive(Serialize, Deserialize)]
struct MusicInfo<'a> {
    pub artist: &'a str,
    pub album: &'a str,
    pub title: &'a str,
    pub track_number: &'a str,
    pub sample_rate: u32,
    pub channels: u8,
    pub bit_depth: u8,
    pub bitrate: u32,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut bt = BTreeSet::new();
    for entry in WalkDir::new(r"") {
        let entry = entry?;
        if entry.path().is_dir() {
            continue;
        }
        let extension = entry.path().extension().and_then(OsStr::to_str);
        if extension != Some("flac") && extension != Some("mp3") {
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
        let properties = tagged_file.properties();
        let sample_rate = properties.sample_rate().unwrap_or(0);
        let channels = properties.channels().unwrap_or(0);
        let bit_depth = properties.bit_depth().unwrap_or(0);
        let bitrate = properties.audio_bitrate().unwrap_or(0);
        let music_info = MusicInfo {
            artist,
            album,
            title,
            track_number,
            sample_rate,
            channels,
            bit_depth,
            bitrate,
        };
        let json = serde_json::to_string(&music_info)?;
        println!("{}", json);
        let hash_128: u128 = xxh3_128(json.as_bytes());
        println!("{:0>32X}", hash_128);
        if !bt.insert(hash_128) {
            println!("conflict");
            return Ok(());
        }
    }
    Ok(())
}

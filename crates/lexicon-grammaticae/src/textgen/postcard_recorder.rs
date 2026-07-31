// src/textgen/postcard_recorder.rs - Postcard-format model recorder.
//
// A drop-in replacement for Burn's `BinFileRecorder` that serializes records
// with the compact, no-std-friendly `postcard` binary format instead of
// bincode. Saved files carry the `.postcard` extension (the recorder appends it,
// exactly as `BinFileRecorder` appended `.bin`).
//
// Self-contained: each quarantined ML module keeps its own identical copy under
// `src/<module>/postcard_recorder.rs`, matching the module-isolation pattern the
// rest of the ML stack uses (e.g. the duplicated `coarse` POS folder). Keep the
// sibling copies in sync.

use std::fs::File;
use std::io::{BufReader, BufWriter, Read, Write};
use std::marker::PhantomData;
use std::path::PathBuf;

use burn::record::{FileRecorder, PrecisionSettings, Recorder, RecorderError};
use burn::tensor::backend::Backend;
use burn::serde::de::DeserializeOwned;
use burn::serde::Serialize;

/// A Burn file recorder that stores records in the [postcard] binary format.
///
/// [postcard]: https://docs.rs/postcard
#[derive(Debug, Clone)]
pub struct PostcardFileRecorder<S: PrecisionSettings> {
    _settings: PhantomData<S>,
}

impl<S: PrecisionSettings> Default for PostcardFileRecorder<S> {
    fn default() -> Self {
        Self { _settings: PhantomData }
    }
}

impl<S: PrecisionSettings> PostcardFileRecorder<S> {
    pub fn new() -> Self {
        Self::default()
    }
}

impl<S: PrecisionSettings, B: Backend> FileRecorder<B> for PostcardFileRecorder<S> {
    fn file_extension() -> &'static str {
        "postcard"
    }
}

impl<S: PrecisionSettings, B: Backend> Recorder<B> for PostcardFileRecorder<S> {
    type Settings = S;
    type RecordArgs = PathBuf;
    type RecordOutput = ();
    type LoadArgs = PathBuf;

    fn save_item<I: Serialize>(
        &self,
        item: I,
        mut file: Self::RecordArgs,
    ) -> Result<(), RecorderError> {
        file.set_extension(<Self as FileRecorder<B>>::file_extension());
        if let Some(parent) = file.parent() {
            std::fs::create_dir_all(parent).ok();
        }
        let bytes = postcard::to_allocvec(&item)
            .map_err(|err| RecorderError::Unknown(err.to_string()))?;
        let mut writer = BufWriter::new(
            File::create(&file).map_err(|err| RecorderError::Unknown(err.to_string()))?,
        );
        writer
            .write_all(&bytes)
            .map_err(|err| RecorderError::Unknown(err.to_string()))?;
        Ok(())
    }

    fn load_item<I: DeserializeOwned>(
        &self,
        file: &mut Self::LoadArgs,
    ) -> Result<I, RecorderError> {
        file.set_extension(<Self as FileRecorder<B>>::file_extension());
        let mut reader = BufReader::new(File::open(&file).map_err(|err| match err.kind() {
            std::io::ErrorKind::NotFound => RecorderError::FileNotFound(err.to_string()),
            _ => RecorderError::Unknown(err.to_string()),
        })?);
        let mut bytes = Vec::new();
        reader
            .read_to_end(&mut bytes)
            .map_err(|err| RecorderError::Unknown(err.to_string()))?;
        postcard::from_bytes(&bytes).map_err(|err| RecorderError::Unknown(err.to_string()))
    }
}

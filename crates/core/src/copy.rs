//! Saving songs as a new playlist. The original is never touched.

use crate::{Source, SourceError, Track};
use std::rc::Rc;

/// How many songs go out at once. Spotify takes no more.
pub const COPY_STEP: usize = 100;

/// Why a song stays out of a copy.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Obstacle {
    /// A file on someone's computer.
    LocalFile,
    Podcast,
    /// The source did not say which song this is.
    Unidentified,
}

/// A playlist that was just created.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct NewPlaylist {
    pub id: String,
    pub url: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CopyProblem {
    /// No readable answer to creating the playlist. It may exist, so only the person can decide to
    /// try again.
    Unclear,
    Source(SourceError),
}

/// A copy on its way. It remembers what already arrived, so running it again only does the rest.
#[derive(Clone, PartialEq, Debug)]
pub struct PlaylistCopy {
    pub name: String,
    songs: Vec<Rc<Track>>,
    created: Option<NewPlaylist>,
}

impl PlaylistCopy {
    /// Takes the songs that can be copied, in their order.
    pub fn new(source: &Source, name: &str, songs: &[Rc<Track>]) -> Self {
        let mut songs = songs.to_vec();
        songs.retain(|song| source.obstacle(song).is_none());
        Self {
            name: name.trim().into(),
            songs,
            created: None,
        }
    }

    pub fn len(&self) -> usize {
        self.songs.len()
    }
    pub fn is_empty(&self) -> bool {
        self.songs.is_empty()
    }

    /// Whether the playlist exists already and only songs are missing.
    pub fn is_started(&self) -> bool {
        self.created.is_some()
    }

    /// Creates the playlist and fills it. `progress` hears how many songs have arrived.
    pub async fn run(
        &mut self,
        source: &Source,
        mut progress: impl FnMut(usize),
    ) -> Result<NewPlaylist, CopyProblem> {
        let (playlist, mut done) = match &self.created {
            // The last songs may have arrived even though the answer did not.
            Some(playlist) => {
                let length = source.playlist_length(&playlist.id).await;
                (playlist.clone(), length.map_err(CopyProblem::Source)?)
            }
            None => {
                let answer = source.create_playlist(&self.name).await;
                let playlist = answer.map_err(|error| match error {
                    SourceError::Offline | SourceError::Unreadable | SourceError::Failed => {
                        CopyProblem::Unclear
                    }
                    error => CopyProblem::Source(error),
                })?;
                self.created = Some(playlist.clone());
                (playlist, 0)
            }
        };
        progress(done.min(self.len()));
        while let Some(rest) = self.songs.get(done..).filter(|rest| !rest.is_empty()) {
            let step = &rest[..rest.len().min(COPY_STEP)];
            let answer = source.add_to_playlist(&playlist.id, step).await;
            answer.map_err(CopyProblem::Source)?;
            done += step.len();
            progress(done);
        }
        Ok(playlist)
    }
}

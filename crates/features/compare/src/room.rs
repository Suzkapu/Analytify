use analytify_core::Track;
use std::{collections::HashSet, rc::Rc};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Mode {
    #[default]
    InCommon,
    /// Also reveals songs that only one person chose.
    AllSongs,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MemberState {
    Choosing,
    /// Confirmed what the group may see, for one revision of the room.
    Ready(u32),
    Disconnected,
    Left,
}

/// A person in the room. The songs stay private, screens only show the name and the state.
#[derive(Clone, PartialEq, Debug)]
pub struct Member {
    pub name: String,
    pub state: MemberState,
    pub songs: Vec<Rc<Track>>,
}

/// A shared comparison. Every change starts a new revision, and old confirmations stop counting.
#[derive(Clone, PartialEq, Debug)]
pub struct Room {
    mode: Mode,
    revision: u32,
    members: Vec<Member>,
}

impl Room {
    pub fn new(mode: Mode, members: Vec<Member>) -> Self {
        Self {
            mode,
            revision: 1,
            members,
        }
    }

    pub fn mode(&self) -> Mode {
        self.mode
    }
    pub fn revision(&self) -> u32 {
        self.revision
    }
    pub fn members(&self) -> &[Member] {
        &self.members
    }

    fn changed(&mut self) {
        self.revision += 1;
        for member in &mut self.members {
            if let MemberState::Ready(_) = member.state {
                member.state = MemberState::Choosing;
            }
        }
    }

    pub fn set_mode(&mut self, mode: Mode) {
        if self.mode != mode {
            self.mode = mode;
            self.changed();
        }
    }

    pub fn choose(&mut self, member: usize, songs: Vec<Rc<Track>>) {
        self.members[member].songs = songs;
        self.changed();
    }

    /// Leaving or losing the connection is a change too. The result disappears for everyone.
    pub fn set_state(&mut self, member: usize, state: MemberState) {
        self.members[member].state = state;
        self.changed();
    }

    /// Returns false if the confirmation belongs to an earlier revision or nothing was chosen.
    pub fn confirm(&mut self, member: usize, revision: u32) -> bool {
        let known = &mut self.members[member];
        let present = !matches!(known.state, MemberState::Left | MemberState::Disconnected);
        let valid = revision == self.revision && present && !known.songs.is_empty();
        if valid {
            known.state = MemberState::Ready(revision);
        }
        valid
    }

    /// Withdraws a confirmation to edit the selection.
    pub fn withdraw(&mut self, member: usize) {
        if let MemberState::Ready(_) = self.members[member].state {
            self.set_state(member, MemberState::Choosing);
        }
    }

    /// The songs the group may see. `None` until everyone confirmed the current revision.
    pub fn result(&self) -> Option<Vec<Rc<Track>>> {
        let active: Vec<_> = self
            .members
            .iter()
            .filter(|m| m.state != MemberState::Left)
            .collect();
        let confirmed = |m: &&Member| m.state == MemberState::Ready(self.revision);
        if active.len() < 2 || !active.iter().all(confirmed) {
            return None;
        }
        let sets: Vec<HashSet<&str>> = active
            .iter()
            .map(|m| m.songs.iter().map(|t| t.id.as_str()).collect())
            .collect();
        let mut seen = HashSet::new();
        let songs = active.iter().flat_map(|m| &m.songs).filter(|t| {
            let wanted = match self.mode {
                Mode::InCommon => sets.iter().all(|s| s.contains(t.id.as_str())),
                Mode::AllSongs => true,
            };
            wanted && seen.insert(t.id.as_str())
        });
        let mut songs: Vec<_> = songs.cloned().collect();
        // The order must not give away who chose what.
        songs.sort_by(|a, b| a.title.cmp(&b.title).then_with(|| a.id.cmp(&b.id)));
        Some(songs)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::combine::tests::track;

    fn room() -> Room {
        let member = |name: &str, ids: &str| Member {
            name: name.into(),
            state: MemberState::Choosing,
            songs: ids.chars().map(track).collect(),
        };
        Room::new(
            Mode::InCommon,
            vec![
                member("me", "CAB"),
                member("Lena", "BCD"),
                member("Jonas", "BE"),
            ],
        )
    }
    fn everyone_confirms(room: &mut Room) {
        for member in 0..room.members().len() {
            room.confirm(member, room.revision());
        }
    }
    fn ids(room: &Room) -> Option<String> {
        let songs = room.result()?;
        Some(songs.iter().map(|t| t.id.as_str()).collect())
    }

    #[test]
    fn nothing_is_revealed_until_everyone_confirmed() {
        let mut room = room();
        room.confirm(0, 1);
        room.confirm(1, 1);
        assert_eq!(ids(&room), None);
        room.confirm(2, 1);
        assert_eq!(ids(&room).as_deref(), Some("B"));
    }

    #[test]
    fn a_change_discards_old_confirmations_and_rejects_late_ones() {
        let mut room = room();
        everyone_confirms(&mut room);
        let old = room.revision();
        room.set_mode(Mode::AllSongs);
        assert_eq!(ids(&room), None);
        assert!(!room.confirm(0, old));
        everyone_confirms(&mut room);
        assert_eq!(ids(&room).as_deref(), Some("ABCDE"));
    }

    #[test]
    fn a_disconnect_pauses_and_leaving_needs_new_confirmations() {
        let mut room = room();
        everyone_confirms(&mut room);
        room.set_state(2, MemberState::Disconnected);
        everyone_confirms(&mut room);
        assert_eq!(ids(&room), None);
        room.set_state(2, MemberState::Left);
        assert_eq!(ids(&room), None);
        everyone_confirms(&mut room);
        assert_eq!(ids(&room).as_deref(), Some("BC"));
    }

    #[test]
    fn an_empty_selection_cannot_be_confirmed() {
        let mut room = room();
        room.choose(0, Vec::new());
        assert!(!room.confirm(0, room.revision()));
    }
}

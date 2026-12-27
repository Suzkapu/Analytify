use analytify_core::{Date, Period, Track};
use std::rc::Rc;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Person {
    pub id: String,
    pub name: String,
}

#[derive(Clone, PartialEq, Debug)]
pub enum Item {
    Playlist {
        id: String,
        name: String,
    },
    /// The saved rankings of one period, read-only. Never the listening history.
    Stats(Period),
}

/// Whose data it is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Direction {
    Mine,
    Theirs,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Status {
    /// The owner offered it, the other person has to accept.
    Offered,
    /// The other person asked for it, the owner has to decide.
    Requested,
    Active,
}

/// Who has to do something next.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Step {
    You,
    Them,
    Nobody,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Share {
    pub id: u32,
    pub person: Person,
    pub item: Item,
    pub direction: Direction,
    pub status: Status,
    /// Last day of access. `None` until someone ends it.
    pub until: Option<Date>,
    /// The songs behind their stats, first place first.
    pub ranking: Vec<Rc<Track>>,
}

impl Share {
    pub fn next_step(&self) -> Step {
        match (self.status, self.direction) {
            (Status::Active, _) => Step::Nobody,
            (Status::Offered, Direction::Theirs) | (Status::Requested, Direction::Mine) => {
                Step::You
            }
            _ => Step::Them,
        }
    }
}

/// Everything about friends and shares of one account.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Social {
    pub friends: Vec<Person>,
    pub incoming: Vec<Person>,
    pub sent: Vec<Person>,
    pub blocked: Vec<Person>,
    pub shares: Vec<Share>,
}

fn take(list: &mut Vec<Person>, id: &str) -> Option<Person> {
    let at = list.iter().position(|p| p.id == id)?;
    Some(list.remove(at))
}

impl Social {
    /// Accepting creates the friendship and nothing else.
    pub fn answer_request(&mut self, id: &str, accept: bool) {
        if let Some(person) = take(&mut self.incoming, id)
            && accept
        {
            self.friends.push(person);
            self.friends.sort_by_key(|p| p.name.to_lowercase());
        }
    }

    pub fn cancel_request(&mut self, id: &str) {
        take(&mut self.sent, id);
    }

    /// Shares are separate and only end if the user asks for it.
    pub fn remove_friend(&mut self, id: &str, end_shares: bool) {
        take(&mut self.friends, id);
        if end_shares {
            self.shares.retain(|s| s.person.id != id);
        }
    }

    /// Stops all contact and every access in both directions.
    pub fn block(&mut self, id: &str) {
        let lists = [&mut self.friends, &mut self.incoming, &mut self.sent];
        let mut person = None;
        for list in lists {
            person = take(list, id).or(person);
        }
        if let Some(person) = person {
            self.blocked.push(person);
        }
        self.shares.retain(|s| s.person.id != id);
    }

    /// Friendship and old access do not come back.
    pub fn unblock(&mut self, id: &str) {
        take(&mut self.blocked, id);
    }

    pub fn shares_with(&self, id: &str) -> usize {
        self.shares.iter().filter(|s| s.person.id == id).count()
    }

    pub fn add_share(
        &mut self,
        person: Person,
        item: Item,
        direction: Direction,
        until: Option<Date>,
    ) {
        let id = self.shares.iter().map(|s| s.id).max().unwrap_or(0) + 1;
        let status = match direction {
            Direction::Mine => Status::Offered,
            Direction::Theirs => Status::Requested,
        };
        self.shares.push(Share {
            id,
            person,
            item,
            direction,
            status,
            until,
            ranking: Vec::new(),
        });
    }

    /// Only the person whose turn it is can decide.
    pub fn answer_share(&mut self, id: u32, accept: bool) {
        if let Some(at) = self.shares.iter().position(|s| s.id == id)
            && self.shares[at].next_step() == Step::You
        {
            if accept {
                self.shares[at].status = Status::Active;
            } else {
                self.shares.remove(at);
            }
        }
    }

    /// Either side can end a share, and an unanswered one can be withdrawn.
    pub fn end_share(&mut self, id: u32) {
        self.shares.retain(|s| s.id != id);
    }

    /// Access ends after its last day.
    pub fn expire(&mut self, today: Date) {
        self.shares
            .retain(|s| s.until.is_none_or(|day| day >= today));
    }

    pub fn open_decisions(&self) -> usize {
        let mine = self.shares.iter().filter(|s| s.next_step() == Step::You);
        mine.count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn person(id: &str) -> Person {
        Person {
            id: id.into(),
            name: id.to_uppercase(),
        }
    }
    fn social() -> Social {
        let mut social = Social {
            friends: vec![person("lena"), person("zoe")],
            incoming: vec![person("marlowe")],
            ..Social::default()
        };
        social.add_share(
            person("lena"),
            Item::Stats(Period::FourWeeks),
            Direction::Mine,
            None,
        );
        social.add_share(
            person("lena"),
            Item::Stats(Period::OneYear),
            Direction::Theirs,
            Some(Date::new(2026, 5, 14)),
        );
        social
    }

    #[test]
    fn becoming_friends_shares_nothing() {
        let mut social = social();
        social.answer_request("marlowe", true);
        let names: Vec<_> = social.friends.iter().map(|p| p.id.as_str()).collect();
        assert_eq!(names, ["lena", "marlowe", "zoe"]);
        assert_eq!(social.shares_with("marlowe"), 0);
    }

    #[test]
    fn blocking_ends_access_and_unblocking_does_not_restore_it() {
        let mut social = social();
        social.block("lena");
        assert_eq!((social.friends.len(), social.shares.len()), (1, 0));
        social.unblock("lena");
        assert_eq!((social.friends.len(), social.shares.len()), (1, 0));
        assert!(social.blocked.is_empty());
    }

    #[test]
    fn removing_a_friend_keeps_shares_unless_asked() {
        let mut kept = social();
        kept.remove_friend("lena", false);
        assert_eq!(kept.shares_with("lena"), 2);
        let mut ended = social();
        ended.remove_friend("lena", true);
        assert_eq!(ended.shares_with("lena"), 0);
    }

    #[test]
    fn only_the_right_person_can_accept() {
        let mut social = social();
        social.answer_share(1, true);
        assert_eq!(social.shares[0].status, Status::Offered);
        assert_eq!(social.open_decisions(), 0);
        social.shares[0].status = Status::Requested;
        assert_eq!(social.open_decisions(), 1);
        social.answer_share(1, true);
        assert_eq!(social.shares[0].status, Status::Active);
        assert_eq!(social.shares[0].next_step(), Step::Nobody);
    }

    #[test]
    fn access_includes_its_last_day() {
        let mut social = social();
        social.expire(Date::new(2026, 5, 14));
        assert_eq!(social.shares.len(), 2);
        social.expire(Date::new(2026, 5, 15));
        assert_eq!(social.shares.len(), 1);
    }
}

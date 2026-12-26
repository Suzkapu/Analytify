//! Every person and secret here is invented.

use analytify_members::{Club, DAY, Problem, Secret};
use analytify_storage::{Change, Engine, FileEngine, MemoryEngine, contract::now as wait};
use std::{cell::Cell, rc::Rc};

/// Some morning in May.
const NOW: i64 = 1_777_788_000_000;

struct Fixture {
    engine: Rc<dyn Engine>,
    club: Club,
    next: Cell<u8>,
}

impl Fixture {
    fn new() -> Self {
        Self::on(Rc::new(MemoryEngine::default()))
    }

    fn on(engine: Rc<dyn Engine>) -> Self {
        Self {
            club: Club::new(engine.clone()),
            engine,
            next: Cell::new(1),
        }
    }

    /// Different every time, like the real source of chance.
    fn chance(&self) -> [u8; 32] {
        self.next.set(self.next.get() + 1);
        [self.next.get(); 32]
    }

    /// The first member, who may invite others. Returns the ID and the session.
    fn owner(&self) -> (String, String) {
        let link = wait(self.club.first_link(self.chance(), NOW)).unwrap();
        self.join(&link.text, "Mira")
    }

    fn join(&self, invitation: &str, name: &str) -> (String, String) {
        let session = self.try_join(invitation, name, NOW).unwrap();
        let member = wait(self.club.member(&session, NOW)).unwrap();
        (member.id, session)
    }

    fn try_join(&self, invitation: &str, name: &str, at: i64) -> Result<String, Problem> {
        let session = Secret::new(self.chance());
        let member = Secret::new(self.chance());
        wait(self.club.join(invitation, name, session, member, at)).map(|secret| secret.text)
    }

    fn invite(&self, session: &str, old: Option<&str>) -> Result<String, Problem> {
        wait(self.club.invite(session, old, self.chance(), NOW)).map(|link| link.text)
    }

    fn names(&self, session: &str) -> Vec<String> {
        let members = wait(self.club.members(session, NOW)).unwrap();
        members.into_iter().map(|member| member.name).collect()
    }

    fn everything(&self) -> String {
        format!("{:?}", wait(self.engine.scan(String::new())).unwrap())
    }
}

#[test]
fn friends_join_with_a_link_and_stay_signed_in() {
    let f = Fixture::new();
    let (mira, session) = f.owner();
    let member = wait(f.club.member(&session, NOW)).unwrap();
    assert_eq!((member.name.as_str(), member.owner), ("Mira", true));
    let link = f.invite(&session, None).unwrap();
    assert_eq!(wait(f.club.invitation(&link, NOW)).unwrap().from, "Mira");
    assert_eq!(wait(f.club.invitation(&link, NOW)).unwrap().renews, None);
    let (jon, theirs) = f.join(&link, "  Jon   Fell ");
    assert_ne!(mira, jon);
    let member = wait(f.club.member(&theirs, NOW)).unwrap();
    assert_eq!((member.name.as_str(), member.owner), ("Jon Fell", false));
    assert_eq!(f.names(&session), ["Jon Fell", "Mira"]);
    assert_eq!(f.names(&theirs), ["Jon Fell", "Mira"]);
}

#[test]
fn a_link_works_once_and_for_a_week() {
    let f = Fixture::new();
    let (_, session) = f.owner();
    let link = f.invite(&session, None).unwrap();
    let last = NOW + 7 * DAY;
    let look = |link: &str, at| wait(f.club.invitation(link, at)).map(|_| ());
    assert_eq!(look(&link, last - 1), Ok(()));
    assert_eq!(look(&link, last), Err(Problem::Expired));
    assert_eq!(f.try_join(&link, "Jon", last), Err(Problem::Expired));
    f.try_join(&link, "Jon", last - 1).unwrap();
    assert_eq!(f.try_join(&link, "Kim", NOW), Err(Problem::Used));
    assert_eq!(look(&link, NOW), Err(Problem::Used));
    assert_eq!(f.try_join("made up", "Kim", NOW), Err(Problem::Unknown));
    assert_eq!(f.names(&session), ["Jon", "Mira"]);
}

#[test]
fn a_bad_name_does_not_use_up_the_link() {
    let f = Fixture::new();
    let (_, session) = f.owner();
    let link = f.invite(&session, None).unwrap();
    let long = "x".repeat(41);
    for name in ["", "  ", "a\u{202e}b", "a\u{0}b", "\u{200b}", long.as_str()] {
        assert_eq!(
            f.try_join(&link, name, NOW),
            Err(Problem::BadName),
            "{name:?}"
        );
    }
    // Nobody can pretend to be someone else.
    assert_eq!(f.try_join(&link, "mira", NOW), Err(Problem::NameTaken));
    f.try_join(&link, &"ü".repeat(40), NOW).unwrap();
}

#[test]
fn only_the_owner_invites() {
    let f = Fixture::new();
    let (mira, session) = f.owner();
    let (_, theirs) = f.join(&f.invite(&session, None).unwrap(), "Jon");
    assert_eq!(f.invite(&theirs, None), Err(Problem::NotAllowed));
    assert_eq!(f.invite(&theirs, Some(&mira)), Err(Problem::NotAllowed));
    assert_eq!(f.invite("made up", None), Err(Problem::SignedOut));
    assert_eq!(f.invite(&session, Some("nobody")), Err(Problem::Unknown));
}

#[test]
fn a_new_link_after_a_lost_device_ends_the_old_sessions() {
    let f = Fixture::new();
    let (_, session) = f.owner();
    let (jon, lost) = f.join(&f.invite(&session, None).unwrap(), "Jon");
    let key = |session: &str| wait(f.club.new_key(session, f.chance(), NOW)).unwrap().text;
    let (key, others) = (key(&lost), key(&session));
    let link = f.invite(&session, Some(&jon)).unwrap();
    // Until someone uses the link nothing changes.
    assert!(wait(f.club.member(&lost, NOW)).is_ok());
    assert!(wait(f.club.by_key(&key)).unwrap().is_some());
    let invitation = wait(f.club.invitation(&link, NOW)).unwrap();
    assert_eq!(invitation.renews.as_deref(), Some("Jon"));
    let (same, fresh) = f.join(&link, "ignored");
    assert_eq!(same, jon);
    assert_eq!(wait(f.club.member(&fresh, NOW)).unwrap().name, "Jon");
    assert_eq!(wait(f.club.member(&lost, NOW)), Err(Problem::SignedOut));
    // The lost device can no longer send plays either.
    assert_eq!(wait(f.club.by_key(&key)), Ok(None));
    assert!(wait(f.club.member(&session, NOW)).is_ok());
    assert!(wait(f.club.by_key(&others)).unwrap().is_some());
}

#[test]
fn the_first_link_belongs_to_the_owner() {
    let f = Fixture::new();
    let first = wait(f.club.first_link(f.chance(), NOW)).unwrap();
    // A new one replaces the old one, which may stand in a history somewhere.
    let second = wait(f.club.first_link(f.chance(), NOW)).unwrap();
    assert_eq!(f.try_join(&first.text, "Mira", NOW), Err(Problem::Unknown));
    let (mira, session) = f.join(&second.text, "Mira");
    let ordinary = f.invite(&session, None).unwrap();
    // Later it lets the same owner in again and never makes a second one.
    let again = wait(f.club.first_link(f.chance(), NOW)).unwrap();
    assert_eq!(f.join(&again.text, "Eve").0, mira);
    let (_, theirs) = f.join(&ordinary, "Jon");
    assert!(!wait(f.club.member(&theirs, NOW)).unwrap().owner);
}

#[test]
fn a_session_lasts_as_long_as_it_is_used() {
    let f = Fixture::new();
    let (_, session) = f.owner();
    let ask = |at| wait(f.club.member(&session, at)).map(|_| ());
    let year = 365 * DAY;
    assert_eq!(ask(NOW + year - 1), Ok(()));
    // That was use enough for another year.
    assert_eq!(ask(NOW + year + year / 2), Ok(()));
    assert_eq!(ask(NOW + 10 * year), Err(Problem::SignedOut));
    let other = Fixture::new();
    let (_, unused) = other.owner();
    assert_eq!(
        wait(other.club.member(&unused, NOW + year)),
        Err(Problem::SignedOut)
    );
}

#[test]
fn using_a_session_every_day_does_not_write_every_day() {
    let f = Fixture::new();
    let (_, session) = f.owner();
    let before = f.everything();
    wait(f.club.member(&session, NOW + 29 * DAY)).unwrap();
    assert_eq!(f.everything(), before);
    wait(f.club.member(&session, NOW + 30 * DAY)).unwrap();
    assert_ne!(f.everything(), before);
}

#[test]
fn signing_out_ends_one_session() {
    let f = Fixture::new();
    let (_, session) = f.owner();
    wait(f.club.sign_out(&session)).unwrap();
    assert_eq!(wait(f.club.member(&session, NOW)), Err(Problem::SignedOut));
    // Twice is no error.
    wait(f.club.sign_out(&session)).unwrap();
}

#[test]
fn a_scrobbler_has_a_key_of_its_own() {
    let f = Fixture::new();
    let (mira, session) = f.owner();
    let member = || wait(f.club.member(&session, NOW)).unwrap();
    assert!(!member().scrobbler);
    let key = || {
        wait(f.club.new_key(&session, f.chance(), NOW))
            .unwrap()
            .text
    };
    let first = key();
    assert!(member().scrobbler);
    let by_key = |key: &str| wait(f.club.by_key(key)).unwrap().map(|member| member.id);
    assert_eq!(by_key(&first), Some(mira.clone()));
    // Neither opens what the other one is for.
    assert_eq!(wait(f.club.member(&first, NOW)), Err(Problem::SignedOut));
    assert_eq!(by_key(&session), None);
    let second = key();
    assert_eq!((by_key(&first), by_key(&second)), (None, Some(mira)));
    wait(f.club.remove_key(&session, NOW)).unwrap();
    assert_eq!(by_key(&second), None);
    assert!(!member().scrobbler);
}

#[test]
fn whoever_leaves_takes_everything_along() {
    let f = Fixture::new();
    let (mira, session) = f.owner();
    let (jon, theirs) = f.join(&f.invite(&session, None).unwrap(), "Jon");
    let (kim, _) = f.join(&f.invite(&session, None).unwrap(), "Kim");
    let key = wait(f.club.new_key(&theirs, f.chance(), NOW)).unwrap().text;
    let link = f.invite(&session, Some(&jon)).unwrap();
    let may = |session: &str, id: &str| wait(f.club.may_remove(session, id, NOW));
    assert_eq!(may(&theirs, &kim), Err(Problem::NotAllowed));
    assert_eq!(may(&theirs, "nobody"), Err(Problem::NotAllowed));
    assert_eq!(may(&session, "nobody"), Err(Problem::Unknown));
    // Without an owner nobody could invite any more.
    assert_eq!(may(&session, &mira), Err(Problem::NotAllowed));
    assert_eq!(may(&session, &kim), Ok(()));
    assert_eq!(may(&theirs, &jon), Ok(()));
    wait(f.club.remove(&jon)).unwrap();
    assert_eq!(wait(f.club.member(&theirs, NOW)), Err(Problem::SignedOut));
    assert_eq!(wait(f.club.by_key(&key)), Ok(None));
    assert_eq!(f.try_join(&link, "Jon", NOW), Err(Problem::Unknown));
    assert!(!f.everything().contains(&jon));
    assert_eq!(f.names(&session), ["Kim", "Mira"]);
    let left = [kim, mira];
    let everyone = wait(f.club.everyone()).unwrap().into_iter();
    assert_eq!(everyone.map(|m| m.id).collect::<Vec<_>>(), left);
}

#[test]
fn no_secret_is_ever_saved() {
    let f = Fixture::new();
    let (_, session) = f.owner();
    let link = f.invite(&session, None).unwrap();
    let key = wait(f.club.new_key(&session, f.chance(), NOW))
        .unwrap()
        .text;
    let saved = f.everything();
    for secret in [session, link, key] {
        assert!(!saved.contains(&secret));
    }
}

#[test]
fn old_links_and_sessions_are_cleared_away() {
    let f = Fixture::new();
    let (_, session) = f.owner();
    f.invite(&session, None).unwrap();
    let count = |kind: &str| wait(f.engine.keys(format!("club/{kind}/"))).unwrap().len();
    assert_eq!((count("invitation"), count("session")), (2, 1));
    // A while longer, so that the link can still say why it does not work.
    wait(f.club.tidy(NOW + 30 * DAY)).unwrap();
    assert_eq!((count("invitation"), count("session")), (2, 1));
    wait(f.club.tidy(NOW + 37 * DAY)).unwrap();
    assert_eq!((count("invitation"), count("session")), (0, 1));
    wait(f.club.tidy(NOW + 365 * DAY)).unwrap();
    assert_eq!((count("session"), count("member")), (0, 1));
}

#[test]
fn a_restart_changes_nothing() {
    let path = std::env::temp_dir().join(format!("analytify-members-{}", std::process::id()));
    let _ = std::fs::remove_file(&path);
    let open = || Fixture::on(Rc::new(FileEngine::open(&path).unwrap()));
    let session = open().owner().1;
    assert_eq!(
        wait(open().club.member(&session, NOW)).unwrap().name,
        "Mira"
    );
    std::fs::remove_file(&path).unwrap();
}

#[test]
fn a_damaged_record_opens_nothing() {
    let f = Fixture::new();
    let (_, session) = f.owner();
    let key = wait(f.engine.keys("club/session/".into()))
        .unwrap()
        .remove(0);
    wait(f.engine.commit(vec![Change::Put(key, "{}".into())])).unwrap();
    let problem = wait(f.club.member(&session, NOW)).unwrap_err();
    assert!(matches!(problem, Problem::Storage(_)));
}

#[test]
fn a_secret_keeps_quiet_and_its_mark_never_changes() {
    let secret = Secret::new([7; 32]);
    assert_eq!(secret.text, "07".repeat(32));
    assert_eq!(format!("{secret:?}"), "Secret { .. }");
    let known = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
    assert_eq!(analytify_members::mark("abc"), known);
}

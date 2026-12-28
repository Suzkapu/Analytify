//! Friends find each other with links only. Every name in here is invented.

use analytify_members::*;
use analytify_storage::contract::now as wait;
use analytify_storage::*;
use std::{cell::Cell, rc::Rc};

const NOW: i64 = 1_778_320_800_000;

struct Place {
    engine: Rc<MemoryEngine>,
    friends: Friends,
    chance: Cell<u8>,
}

impl Place {
    /// Mira, Jon and Ada have chosen a name but know nobody.
    fn new() -> Self {
        let engine = Rc::<MemoryEngine>::default();
        let friends = Friends::new(engine.clone());
        for (id, name) in [("mira", "Mira"), ("jon", "jon"), ("ada", "Ada")] {
            wait(friends.introduce(id, name, None)).unwrap();
        }
        Self {
            engine,
            friends,
            chance: Cell::new(0),
        }
    }

    fn chance(&self) -> [u8; 32] {
        self.chance.set(self.chance.get() + 1);
        [self.chance.get(); 32]
    }

    fn invite(&self, from: &str, now: i64) -> Result<String, Refusal> {
        wait(self.friends.invite(from, self.chance(), now)).map(|link| link.text)
    }

    fn connect(&self, a: &str, b: &str) {
        let link = self.invite(a, NOW).unwrap();
        wait(self.friends.accept(b, &link, NOW)).unwrap();
    }

    fn names(&self, me: &str) -> Vec<String> {
        let friends = wait(self.friends.list(me)).unwrap();
        friends.into_iter().map(|friend| friend.face.name).collect()
    }

    fn open(&self, me: &str, now: i64) -> Vec<OpenInvitation> {
        wait(self.friends.invitations(me, now)).unwrap()
    }

    fn records(&self) -> Vec<(String, String)> {
        wait(self.engine.scan(String::new())).unwrap()
    }
}

#[test]
fn a_link_makes_one_friendship_however_often_it_is_opened() {
    let place = Place::new();
    let friends = &place.friends;
    let link = place.invite("mira", NOW).unwrap();
    let mira = Face {
        name: "Mira".into(),
        picture: None,
    };
    assert_eq!(wait(friends.look("jon", &link, NOW)), Ok(mira.clone()));
    assert!(place.names("jon").is_empty(), "looking accepts nothing");
    for later in [0, 1, 40 * DAY] {
        assert_eq!(wait(friends.accept("jon", &link, NOW + later)), Ok(()));
    }
    let friend = Friend {
        id: "mira".into(),
        face: mira,
        since_ms: NOW,
    };
    assert_eq!(wait(friends.list("jon")).unwrap(), [friend]);
    assert_eq!(place.names("mira"), ["jon"]);
    for (a, b, known) in [
        ("mira", "jon", true),
        ("jon", "mira", true),
        ("ada", "jon", false),
    ] {
        assert_eq!(wait(friends.are_friends(a, b)), Ok(known));
    }
    // It was for one person, and a friend can't take it back by declining.
    assert_eq!(wait(friends.look("ada", &link, NOW)), Err(Refusal::Used));
    assert_eq!(wait(friends.accept("ada", &link, NOW)), Err(Refusal::Used));
    assert_eq!(wait(friends.decline("jon", &link, NOW)), Err(Refusal::Used));
    assert!(place.names("ada").is_empty());
    place.connect("jon", "ada");
    assert_eq!(place.names("jon"), ["Ada", "Mira"]);
    // Friends who send each other another link stay friends, and it still works for someone else.
    let second = place.invite("mira", NOW).unwrap();
    assert_eq!(wait(friends.accept("jon", &second, NOW)), Ok(()));
    assert_eq!(wait(friends.accept("ada", &second, NOW)), Ok(()));
}

#[test]
fn a_link_that_does_not_work_says_why() {
    let place = Place::new();
    let friends = &place.friends;
    let link = place.invite("mira", NOW).unwrap();
    let answer = |me: &str, link: &str, now| wait(friends.accept(me, link, now));
    assert_eq!(answer("mira", &link, NOW), Err(Refusal::Yourself));
    assert_eq!(answer("jon", "invented", NOW), Err(Refusal::Unknown));
    assert_eq!(answer("jon", &link, NOW + 7 * DAY), Err(Refusal::Expired));
    assert_eq!(
        wait(friends.decline("jon", &link, NOW + 7 * DAY)),
        Err(Refusal::Expired)
    );

    let id = place.open("mira", NOW).remove(0).id;
    assert_eq!(
        answer("jon", &id, NOW),
        Err(Refusal::Unknown),
        "an ID is no link"
    );
    for (me, id) in [("jon", id.as_str()), ("mira", "invented")] {
        assert_eq!(wait(friends.cancel(me, id)), Err(Refusal::Unknown));
        let renewed = wait(friends.renew(me, id, [99; 32], NOW));
        assert_eq!(renewed.unwrap_err(), Refusal::Unknown);
    }
    assert_eq!(wait(friends.cancel("mira", &id)), Ok(()));
    assert_eq!(wait(friends.cancel("mira", &id)), Ok(()));
    assert_eq!(answer("jon", &link, NOW), Err(Refusal::Cancelled));
    assert!(place.open("mira", NOW).is_empty());
    assert!(place.names("mira").is_empty());

    let link = place.invite("mira", NOW).unwrap();
    let id = place.open("mira", NOW).remove(0).id;
    assert_eq!(answer("jon", &link, NOW + 7 * DAY - 1), Ok(()));
    assert_eq!(wait(friends.cancel("mira", &id)), Err(Refusal::Used));
    let renewed = wait(friends.renew("mira", &id, [99; 32], NOW));
    assert_eq!(renewed.unwrap_err(), Refusal::Used);
}

#[test]
fn a_renewed_link_replaces_the_one_before() {
    let place = Place::new();
    let friends = &place.friends;
    let old = place.invite("mira", NOW).unwrap();
    let id = place.open("mira", NOW).remove(0).id;
    // Also when it has already run out.
    let later = NOW + 8 * DAY;
    assert!(place.open("mira", later).is_empty());
    let new = wait(friends.renew("mira", &id, place.chance(), later)).unwrap();
    let open = place.open("mira", later);
    assert_eq!(open.len(), 1);
    assert_eq!(open[0].until_ms, later + 7 * DAY);
    assert_eq!(
        wait(friends.accept("jon", &old, later)),
        Err(Refusal::Cancelled)
    );
    assert_eq!(wait(friends.accept("jon", &new.text, later)), Ok(()));
}

#[test]
fn twenty_links_can_be_open() {
    let place = Place::new();
    let friends = &place.friends;
    for hour in 0..20 {
        place.invite("mira", NOW + hour).unwrap();
    }
    assert_eq!(place.invite("mira", NOW + 20), Err(Refusal::TooMany));
    assert!(
        place.invite("jon", NOW + 20).is_ok(),
        "everyone has their own"
    );
    let open = place.open("mira", NOW + 20);
    assert!(open.is_sorted_by_key(|link| link.until_ms));
    // Renewing one of them makes no more of them.
    let renew = |id: &str, now| wait(friends.renew("mira", id, place.chance(), now)).map(|_| ());
    assert_eq!(renew(&open[19].id, NOW + 20), Ok(()));
    assert_eq!(place.open("mira", NOW + 20).len(), 20);
    // The first one runs out and makes room. Renewing it then would be one too many again.
    let later = NOW + 7 * DAY;
    assert!(place.invite("mira", later).is_ok());
    assert_eq!(renew(&open[0].id, later), Err(Refusal::TooMany));
}

#[test]
fn making_and_cancelling_links_has_an_end() {
    let place = Place::new();
    let cancel_all = |now| {
        for link in place.open("mira", now) {
            wait(place.friends.cancel("mira", &link.id)).unwrap();
        }
    };
    for _ in 0..99 {
        place.invite("mira", NOW).unwrap();
        cancel_all(NOW);
    }
    place.invite("mira", NOW).unwrap();
    let last = place.open("mira", NOW).remove(0).id;
    let renew = |now| wait(place.friends.renew("mira", &last, place.chance(), now)).map(|_| ());
    assert_eq!(renew(NOW), Err(Refusal::TooMany));
    assert_eq!(place.open("mira", NOW).len(), 1, "the last one still works");
    cancel_all(NOW);
    assert_eq!(place.invite("mira", NOW), Err(Refusal::TooMany));
    assert!(place.invite("jon", NOW).is_ok());
    assert_eq!(renew(NOW + 7 * DAY), Ok(()));
}

#[test]
fn someone_is_known_as_long_as_anything_is_left() {
    let place = Place::new();
    let friends = &place.friends;
    let knows = |id: &str| wait(friends.knows(id)).unwrap();
    assert!(knows("mira") && !knows("eve"));
    wait(friends.introduce("eve", "Eve", None)).unwrap();
    wait(friends.block("mira", "eve")).unwrap();
    wait(friends.clear("eve")).unwrap();
    // Mira's block needs the ID, but it is nobody else's.
    assert!(knows("eve") && !knows("adam"));
    wait(friends.unblock("mira", "eve")).unwrap();
    assert!(!knows("eve"));
}

#[test]
fn after_a_no_the_same_person_has_to_wait() {
    let place = Place::new();
    let friends = &place.friends;
    let link = place.invite("mira", NOW).unwrap();
    assert_eq!(wait(friends.decline("jon", &link, NOW)), Ok(()));
    assert_eq!(wait(friends.accept("jon", &link, NOW)), Err(Refusal::Used));
    let days = 30 * DAY;
    let link = place.invite("mira", NOW + days - 1).unwrap();
    for now in [NOW + days - 1, NOW + days] {
        let expected = if now < NOW + days {
            Err(Refusal::Declined)
        } else {
            Ok(())
        };
        assert_eq!(wait(friends.look("jon", &link, now)).map(|_| ()), expected);
    }
    // The person who said no may still ask, and others are not affected.
    let other = place.invite("mira", NOW).unwrap();
    assert_eq!(wait(friends.accept("ada", &other, NOW)), Ok(()));
    let back = place.invite("jon", NOW).unwrap();
    assert_eq!(wait(friends.accept("mira", &back, NOW)), Ok(()));
    assert_eq!(place.names("jon"), ["Mira"]);
}

#[test]
fn two_people_can_decline_each_other() {
    let place = Place::new();
    for (from, to) in [("mira", "jon"), ("jon", "mira")] {
        let link = place.invite(from, NOW).unwrap();
        assert_eq!(wait(place.friends.decline(to, &link, NOW)), Ok(()));
    }
    for (from, to) in [("mira", "jon"), ("jon", "mira")] {
        let link = place.invite(from, NOW).unwrap();
        let answer = wait(place.friends.accept(to, &link, NOW));
        assert_eq!(answer, Err(Refusal::Declined), "{from} to {to}");
    }
}

#[test]
fn a_removed_friend_has_no_access_but_may_come_back() {
    let place = Place::new();
    place.connect("mira", "jon");
    place.connect("mira", "ada");
    assert_eq!(wait(place.friends.remove("jon", "mira")), Ok(()));
    assert_eq!(wait(place.friends.remove("jon", "mira")), Ok(()));
    assert_eq!(wait(place.friends.are_friends("mira", "jon")), Ok(false));
    assert_eq!(place.names("mira"), ["Ada"]);
    place.connect("mira", "jon");
    assert_eq!(place.names("mira"), ["Ada", "jon"]);
}

#[test]
fn a_block_ends_contact_on_both_sides_and_stays_secret() {
    let place = Place::new();
    let friends = &place.friends;
    place.connect("mira", "jon");
    for _ in 0..2 {
        assert_eq!(wait(friends.block("mira", "jon")), Ok(()));
    }
    assert!(place.names("mira").is_empty() && place.names("jon").is_empty());
    let jon = Face {
        name: "jon".into(),
        picture: None,
    };
    assert_eq!(
        wait(friends.blocked("mira")).unwrap(),
        [("jon".into(), jon)]
    );
    assert!(wait(friends.blocked("jon")).unwrap().is_empty());
    let refused = |from: &str, to: &str| {
        let link = place.invite(from, NOW).unwrap();
        for answer in [
            wait(friends.look(to, &link, NOW)).map(|_| ()),
            wait(friends.accept(to, &link, NOW)),
            wait(friends.decline(to, &link, NOW)),
        ] {
            // The same answer as for a link that never existed.
            assert_eq!(answer, Err(Refusal::Unknown), "{from} to {to}");
        }
    };
    refused("jon", "mira");
    refused("mira", "jon");

    // Both blocked each other, so one of them alone can't end it.
    wait(friends.block("jon", "mira")).unwrap();
    wait(friends.unblock("mira", "jon")).unwrap();
    assert!(wait(friends.blocked("mira")).unwrap().is_empty());
    assert_eq!(wait(friends.blocked("jon")).unwrap().len(), 1);
    refused("jon", "mira");
    wait(friends.unblock("jon", "mira")).unwrap();
    assert!(place.names("mira").is_empty(), "nothing comes back");
    place.connect("jon", "mira");
    assert_eq!(wait(friends.block("mira", "mira")), Err(Refusal::Yourself));
    assert_eq!(wait(friends.block("mira", "nobody")), Err(Refusal::Unknown));
}

#[test]
fn others_see_a_name_and_a_picture_that_are_safe_to_show() {
    let place = Place::new();
    let friends = &place.friends;
    let picture = "https://pictures.example/mira.jpg";
    wait(friends.introduce("mira", "  Mira   M. ", Some(picture))).unwrap();
    let link = place.invite("mira", NOW).unwrap();
    let face = wait(friends.look("jon", &link, NOW)).unwrap();
    assert_eq!(
        (face.name.as_str(), face.picture.as_deref()),
        ("Mira M.", Some(picture))
    );
    for name in [
        "",
        " ",
        "Mi\u{2060}ra",
        "Mira\u{feff}",
        "Mi\u{7}ra",
        "Mi\u{202e}ra",
        &"a".repeat(41),
    ] {
        assert_eq!(
            wait(friends.introduce("mira", name, None)),
            Err(Refusal::BadName)
        );
    }
    let long = format!("https://{}", "a".repeat(493));
    for address in [
        "http://pictures.example/a",
        "javascript:1",
        "https://a b",
        "",
        &long,
    ] {
        let answer = wait(friends.introduce("mira", "Mira", Some(address)));
        assert_eq!(answer, Err(Refusal::BadPicture), "{address}");
    }
    assert_eq!(
        wait(friends.introduce("mira", "Mira", Some(&long[..500]))),
        Ok(())
    );
    // Who has no name can neither ask nor answer.
    assert_eq!(place.invite("nobody", NOW), Err(Refusal::NoFace));
    let link = place.invite("mira", NOW).unwrap();
    assert_eq!(
        wait(friends.accept("nobody", &link, NOW)),
        Err(Refusal::NoFace)
    );
    assert_eq!(
        wait(friends.accept("jon", &link, NOW)),
        Ok(()),
        "the link still works"
    );
}

#[test]
fn whoever_leaves_takes_everything_along() {
    let place = Place::new();
    let before = place.records();
    wait(place.friends.introduce("eve", "Eve", None)).unwrap();
    place.connect("eve", "jon");
    wait(place.friends.block("eve", "mira")).unwrap();
    let declined = place.invite("ada", NOW).unwrap();
    wait(place.friends.decline("eve", &declined, NOW)).unwrap();
    let link = place.invite("eve", NOW).unwrap();
    for _ in 0..2 {
        assert_eq!(wait(place.friends.clear("eve")), Ok(()));
    }
    let left = place.records().into_iter();
    let left: Vec<_> = left.filter(|(key, _)| !key.contains("link/")).collect();
    assert_eq!(left, before);
    assert_eq!(
        wait(place.friends.look("ada", &link, NOW)),
        Err(Refusal::Unknown)
    );
}

#[test]
fn leaving_and_coming_back_does_not_get_around_a_block_or_a_no() {
    let place = Place::new();
    let friends = &place.friends;
    let before = place.records();
    let join = || wait(friends.introduce("eve", "Eve", None)).unwrap();
    join();
    wait(friends.block("mira", "eve")).unwrap();
    let link = place.invite("eve", NOW).unwrap();
    wait(friends.decline("jon", &link, NOW)).unwrap();
    for _ in 0..2 {
        wait(friends.clear("eve")).unwrap();
        // Nothing left says who it was.
        assert!(
            place
                .records()
                .iter()
                .all(|(_, text)| !text.contains("eve"))
        );
        assert!(wait(friends.blocked("mira")).unwrap().is_empty());
        join();
        let link = place.invite("eve", NOW + 1).unwrap();
        let answer = |me: &str| wait(friends.accept(me, &link, NOW + 1));
        assert_eq!(answer("mira"), Err(Refusal::Unknown));
        assert_eq!(answer("jon"), Err(Refusal::Declined));
        assert_eq!(wait(friends.blocked("mira")).unwrap()[0].0, "eve");
    }
    // The refusal ends as always, also while the person is gone.
    wait(friends.clear("eve")).unwrap();
    wait(friends.tidy(NOW + 30 * DAY)).unwrap();
    let pairs = || {
        wait(place.engine.keys("friends/pair/".into()))
            .unwrap()
            .len()
    };
    assert_eq!(pairs(), 1);
    // Only Mira can end the block.
    join();
    wait(friends.unblock("mira", "eve")).unwrap();
    assert_eq!(pairs(), 0);
    place.connect("eve", "mira");
    wait(friends.block("mira", "eve")).unwrap();
    // If both are gone, so is the block.
    wait(friends.clear("eve")).unwrap();
    wait(friends.clear("mira")).unwrap();
    let mira = wait(place.engine.scan("friends/face/".into())).unwrap();
    assert_eq!((pairs(), mira.len()), (0, before.len() - 1));
}

#[test]
fn old_links_and_refusals_are_cleared_away() {
    let place = Place::new();
    let friends = &place.friends;
    let before = place.records();
    let link = place.invite("mira", NOW).unwrap();
    let declined = place.invite("ada", NOW).unwrap();
    wait(friends.decline("jon", &declined, NOW)).unwrap();
    let gone = NOW + 37 * DAY;
    wait(friends.tidy(gone - 1)).unwrap();
    assert_eq!(
        wait(friends.accept("jon", &link, gone - 1)),
        Err(Refusal::Expired)
    );
    wait(friends.tidy(gone)).unwrap();
    assert_eq!(place.records(), before);
    // The moment the pause ends, nothing of it is left.
    let declined = place.invite("ada", NOW).unwrap();
    wait(friends.decline("jon", &declined, NOW)).unwrap();
    wait(friends.tidy(NOW + 30 * DAY)).unwrap();
    let pairs = wait(place.engine.keys("friends/pair/".into())).unwrap();
    assert!(pairs.is_empty(), "{pairs:?}");

    let declined = place.invite("ada", NOW).unwrap();
    wait(friends.decline("jon", &declined, NOW)).unwrap();
    wait(friends.block("mira", "jon")).unwrap();
    wait(friends.tidy(NOW + 30 * DAY - 1)).unwrap();
    let again = place.invite("ada", NOW + 29 * DAY).unwrap();
    let answer = wait(friends.accept("jon", &again, NOW + 30 * DAY - 1));
    assert_eq!(answer, Err(Refusal::Declined));
    wait(friends.tidy(gone)).unwrap();
    assert_eq!(
        wait(friends.blocked("mira")).unwrap().len(),
        1,
        "a block never runs out"
    );
}

#[test]
fn a_stolen_file_opens_nothing_and_a_damaged_one_is_reported() {
    let place = Place::new();
    let link = place.invite("mira", NOW).unwrap();
    assert!(
        !place
            .records()
            .iter()
            .any(|(k, v)| k.contains(&link) || v.contains(&link))
    );
    for (key, _) in place.records() {
        let put = Change::Put(key.clone(), "{}".into());
        wait(place.engine.commit(vec![put])).unwrap();
    }
    let damaged = |answer: Refusal| matches!(answer, Refusal::Storage(StoreError::Damaged(_)));
    assert!(damaged(
        wait(place.friends.look("jon", &link, NOW)).unwrap_err()
    ));
    assert!(damaged(
        wait(place.friends.invitations("mira", NOW)).unwrap_err()
    ));
}

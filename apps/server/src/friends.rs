use crate::{House, Problem};
use analytify_members::{Face, Friends, Refusal, mark};
use serde::Deserialize;
use serde_json::{Value, json};

/// What a device wants to do about friends. Links stay in the body, so they never end up in a log.
#[derive(Deserialize)]
#[serde(tag = "do", rename_all = "kebab-case")]
pub enum Wish {
    /// Sets what others see.
    Introduce {
        name: String,
        picture: Option<String>,
    },
    Invite,
    Renew {
        id: String,
    },
    Cancel {
        id: String,
    },
    Look {
        link: String,
    },
    Accept {
        link: String,
    },
    Decline {
        link: String,
    },
    Remove {
        id: String,
    },
    Block {
        id: String,
    },
    Unblock {
        id: String,
    },
}

/// The short name of a refusal, as it stands in an answer.
impl From<Refusal> for Problem {
    fn from(refusal: Refusal) -> Self {
        Self::Friends(match refusal {
            Refusal::Unknown => "unknown",
            Refusal::Expired => "expired",
            Refusal::Used => "used",
            Refusal::Cancelled => "cancelled",
            Refusal::Yourself => "yourself",
            Refusal::Declined => "declined",
            Refusal::TooMany => "too-many",
            Refusal::BadName => "bad-name",
            Refusal::BadPicture => "bad-picture",
            Refusal::NoFace => "no-face",
            Refusal::Storage(error) => return Self::Storage(error),
        })
    }
}

fn shown(id: &str, face: &Face) -> Value {
    json!({ "id": id, "name": face.name, "picture": face.picture })
}

impl House {
    /// Friends know each other by a mark, because the Spotify ID of someone is nobody's business.
    pub(crate) fn friends(&self) -> Friends {
        Friends::new(self.engine.clone())
    }

    async fn asks_about_friends(&self, key: &str) -> Result<String, Problem> {
        if !self.friends_on {
            return Err(Problem::SwitchedOff);
        }
        Ok(mark(&self.by_key(key).await?.id))
    }

    /// Everything the page about friends shows.
    pub async fn circle(&self, key: &str) -> Result<Value, Problem> {
        let me = self.asks_about_friends(key).await?;
        let friends = self.friends();
        let list = friends.list(&me).await?.into_iter().map(|friend| {
            let mut shown = shown(&friend.id, &friend.face);
            shown["since_ms"] = friend.since_ms.into();
            shown
        });
        let open = friends.invitations(&me, (self.clock)().utc_ms).await?;
        let open = open.iter();
        let blocked = friends.blocked(&me).await?;
        let blocked = blocked.iter().map(|(id, face)| shown(id, face));
        let face = friends.face(&me).await?;
        Ok(json!({
            "me": face.map(|face| shown(&me, &face)),
            "friends": list.collect::<Vec<_>>(),
            "invitations": open
                .map(|link| json!({ "id": link.id, "until_ms": link.until_ms }))
                .collect::<Vec<_>>(),
            "blocked": blocked.collect::<Vec<_>>(),
        }))
    }

    pub async fn befriend(&self, key: &str, wish: Wish) -> Result<Value, Problem> {
        let me = self.asks_about_friends(key).await?;
        let (friends, now) = (self.friends(), (self.clock)().utc_ms);
        match wish {
            Wish::Introduce { name, picture } => {
                friends.introduce(&me, &name, picture.as_deref()).await?;
            }
            Wish::Invite => {
                let link = friends.invite(&me, crate::house::chance(), now).await?;
                return Ok(json!({ "link": link.text }));
            }
            Wish::Renew { id } => {
                let link = friends.renew(&me, &id, crate::house::chance(), now).await?;
                return Ok(json!({ "link": link.text }));
            }
            Wish::Look { link } => {
                let face = friends.look(&me, &link, now).await?;
                return Ok(json!({ "name": face.name, "picture": face.picture }));
            }
            Wish::Cancel { id } => friends.cancel(&me, &id).await?,
            Wish::Accept { link } => friends.accept(&me, &link, now).await?,
            Wish::Decline { link } => friends.decline(&me, &link, now).await?,
            Wish::Remove { id } => friends.remove(&me, &id).await?,
            Wish::Block { id } => friends.block(&me, &id).await?,
            Wish::Unblock { id } => friends.unblock(&me, &id).await?,
        }
        Ok(json!({}))
    }
}

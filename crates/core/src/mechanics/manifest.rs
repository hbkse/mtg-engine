//! Manifest (keyword action 701.40) and manifest dread (701.62): builders
//! over `Effect::PutOntoBattlefieldFaceDown` and `Effect::ManifestDread`
//! (each time a `ChooseCards` choice of the top two cards, then the
//! event); the face-down permanent is rule 708's (`mechanics::face_down`).
//!
//! - 701.40a: the card is turned face down and put onto the battlefield, a
//!   2/2 creature with no text, name, subtypes or mana cost: a manifested
//!   permanent while it stays face down.
//! - 701.40b-d: its controller may turn it face up any time they have
//!   priority for its mana cost if it's a creature card (or for its morph
//!   or disguise cost; `GameAction::TurnFaceUp`).
//! - 701.40e: several cards are manifested one at a time; 701.40f: one
//!   that can't enter the battlefield stays where it was, face up.
//! - 701.40h: see rule 708.
//! - 701.62a: manifest dread: look at the top two cards of your library,
//!   manifest one, put the rest into your graveyard; 701.62b: "whenever a
//!   player manifests dread" triggers after that process is complete, even
//!   if some or all of it was impossible (`GameEvent::ManifestedDread`,
//!   `Trigger::manifests_dread`).

use crate::ability::{Trigger, Who};
use crate::effect::{Amount, Effect, Objects, PlayerRef};
use crate::event::{EventFilter, EventKind};
use crate::mechanics::face_down::FaceDown;

impl Effect {
    /// "Manifest [these cards]" (rule 701.40a).
    pub fn manifest(what: Objects) -> Effect {
        Effect::PutOntoBattlefieldFaceDown {
            what,
            face_down: FaceDown::Manifest,
            under: None,
            tapped: false,
        }
    }

    /// "Manifest the top [N] card(s) of your library" (rules 701.40a,
    /// 701.40e).
    pub fn manifest_top(count: i32) -> Effect {
        Effect::manifest(Objects::TopOfLibrary {
            of: PlayerRef::Controller,
            count: Box::new(Amount::Fixed(count)),
        })
    }

    /// "Manifest dread" (rule 701.62a): look at the top two cards of your
    /// library, manifest one of them, then put the others into your
    /// graveyard (`Effect::ManifestDread`, which fires
    /// `GameEvent::ManifestedDread`, 701.62b).
    pub fn manifest_dread() -> Effect {
        Effect::manifest_dread_by(PlayerRef::Controller)
    }

    /// "[Player] manifests dread" (rule 701.62a): "its controller manifests
    /// dread", "the exiled card's owner manifests dread"; the permanent is
    /// theirs (701.40a: under their control).
    pub fn manifest_dread_by(player: PlayerRef) -> Effect {
        Effect::ManifestDread {
            player,
            times: Amount::Fixed(1),
        }
    }

    /// "Manifest dread X times" (rules 701.62a, 608.2c). Its result (`Objects::named`) is every creature manifested this way ("then
    /// put X +1/+1 counters on each of those creatures").
    pub fn manifest_dread_times(times: Amount) -> Effect {
        Effect::ManifestDread {
            player: PlayerRef::Controller,
            times,
        }
    }
}

impl Trigger {
    /// "Whenever [who] manifest(s) dread" (rule 701.62b: after the process is
    /// complete, even if some or all of it was impossible). The card put into
    /// the graveyard this way, if any, is `Objects::Triggering` ("put a card
    /// you put into your graveyard this way into your hand"), the player
    /// `PlayerRef::Triggering`.
    pub fn manifests_dread(who: Who) -> Trigger {
        Trigger::On(EventFilter::new(EventKind::ManifestedDread).by(who))
    }
}

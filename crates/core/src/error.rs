//! Why an action was rejected. Applying an invalid action never changes the
//! game state; the caller keeps the state it had.
//!
//! Each refusal shows as one catalog message (`i18n/en/errors.ftl`:
//! `Display`, [`InvalidAction::message`]);
//! a variant's `reason` is a [`Message`] kept to render then.

use crate::i18n::{Arg, Message, msg};
use crate::ids::{ObjectId, PlayerId};
use crate::state::{Decision, GameState};
use crate::target::Target;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub enum InvalidAction {
    GameOver,
    NoSuchPlayer(PlayerId),
    PlayerNotInGame(PlayerId),
    NoPriority {
        player: PlayerId,
    },
    DecisionPending {
        decision: Box<Decision>,
    },
    NoDecisionPending,
    WrongPlayer {
        player: PlayerId,
        expected: PlayerId,
    },
    NoSuchObject(ObjectId),
    WrongZone {
        object: ObjectId,
    },
    NotController {
        player: PlayerId,
        object: ObjectId,
    },
    NotALand {
        object: ObjectId,
    },
    CannotCastLand {
        object: ObjectId,
    },
    LandLimitReached,
    SorceryTiming,
    /// `reason`: why, as a message (plain text in refusals saved before
    /// reasons were messages).
    CannotPayCost {
        reason: Message,
    },
    UnexpectedX {
        x: u32,
    },
    WrongTargetCount {
        expected: usize,
        got: usize,
    },
    IllegalTarget {
        index: usize,
        target: Target,
    },
    NoSuchActivatedAbility {
        object: ObjectId,
        index: usize,
    },
    AlreadyTapped {
        object: ObjectId,
    },
    SummoningSick {
        object: ObjectId,
    },
    IllegalAttacker {
        object: ObjectId,
        reason: Message,
    },
    IllegalBlocker {
        object: ObjectId,
        reason: Message,
    },
    InvalidChoice {
        reason: Message,
    },
    /// Rule 616.1e: a `GameAction::WithReplacementOrder` override that
    /// doesn't fit: no replacement-order choice with that index was made
    /// by the action, or the order isn't a permutation of its effects.
    InvalidReplacementOrder {
        choice: usize,
        reason: Message,
    },
    /// Rule 107.4f: more of the cost's symbols were to be paid with life
    /// (`Payment::phyrexian_life`), or others (`Payment::life_for`), than
    /// `payable`, those that may be (`ManaCost::life_symbols`).
    NotPayableWithLife {
        cost: crate::mana::ManaCost,
        payable: Vec<crate::mana::ManaSymbol>,
    },
    LoyaltyAlreadyActivated {
        object: ObjectId,
    },
    NotEnoughLoyalty {
        object: ObjectId,
    },
    /// The rules need these cards' or tokens' definitions, which the
    /// game's card table (`GameState::card_table`) doesn't have: a card
    /// named for a choice (201.4), a token to create, a dungeon to venture
    /// into. Add them (`GameState::add_card_definitions`) and send the
    /// action again (`card_table::apply_with_cards` does both from a card
    /// source).
    MissingCards {
        cards: Vec<crate::card::OracleId>,
    },
}

impl InvalidAction {
    /// The refusal as one message.
    pub fn message(&self) -> Message {
        use InvalidAction as E;
        let id = |o: &ObjectId| o.to_string();
        let p = |p: &PlayerId| p.to_string();
        match self {
            E::GameOver => msg!("errors-game-over"),
            E::NoSuchPlayer(player) => msg!("errors-no-such-player", player = p(player)),
            E::PlayerNotInGame(player) => msg!("errors-player-not-in-game", player = p(player)),
            E::NoPriority { player } => msg!("errors-no-priority", player = p(player)),
            E::DecisionPending { decision } => msg!(
                "errors-decision-pending",
                decision = crate::queries::describe::describe_decision(decision)
            ),
            E::NoDecisionPending => msg!("errors-no-decision-pending"),
            E::WrongPlayer { player, expected } => msg!(
                "errors-wrong-player",
                player = p(player),
                expected = p(expected)
            ),
            E::NoSuchObject(object) => msg!("errors-no-such-object", object = id(object)),
            E::WrongZone { object } => msg!("errors-wrong-zone", object = id(object)),
            E::NotController { player, object } => msg!(
                "errors-not-controller",
                player = p(player),
                object = id(object)
            ),
            E::NotALand { object } => msg!("errors-not-a-land", object = id(object)),
            E::CannotCastLand { object } => msg!("errors-cannot-cast-land", object = id(object)),
            E::LandLimitReached => msg!("errors-land-limit-reached"),
            E::SorceryTiming => msg!("errors-sorcery-timing"),
            E::CannotPayCost { reason } => msg!("errors-cannot-pay-cost", reason = reason.clone()),
            E::UnexpectedX { x } => msg!("errors-unexpected-x", x = *x),
            E::WrongTargetCount { expected, got } => msg!(
                "errors-wrong-target-count",
                expected = *expected,
                got = *got
            ),
            E::IllegalTarget { index, target } => msg!(
                "errors-illegal-target",
                number = index + 1,
                target = target.to_string()
            ),
            E::NoSuchActivatedAbility { object, index } => msg!(
                "errors-no-such-activated-ability",
                object = id(object),
                index = *index
            ),
            E::AlreadyTapped { object } => msg!("errors-already-tapped", object = id(object)),
            E::SummoningSick { object } => msg!("errors-summoning-sick", object = id(object)),
            // Rules 508.1d / 509.1c: it's staying back that isn't allowed.
            E::IllegalAttacker { object, reason } | E::IllegalBlocker { object, reason }
                if matches!(
                    reason.key.as_ref(),
                    "errors-attack-requirements" | "errors-block-requirements"
                ) =>
            {
                msg!(
                    "errors-creature-required",
                    object = id(object),
                    reason = reason.clone()
                )
            }
            E::IllegalAttacker { object, reason } => msg!(
                "errors-illegal-attacker",
                object = id(object),
                reason = reason.clone()
            ),
            E::IllegalBlocker { object, reason } => msg!(
                "errors-illegal-blocker",
                object = id(object),
                reason = reason.clone()
            ),
            E::InvalidChoice { reason } => msg!("errors-invalid-choice", reason = reason.clone()),
            E::InvalidReplacementOrder { choice, reason } => msg!(
                "errors-invalid-replacement-order",
                choice = *choice,
                reason = reason.clone()
            ),
            E::LoyaltyAlreadyActivated { object } => {
                msg!("errors-loyalty-already-activated", object = id(object))
            }
            E::NotEnoughLoyalty { object } => {
                msg!("errors-not-enough-loyalty", object = id(object))
            }
            E::NotPayableWithLife { cost, payable } => msg!(
                "errors-phyrexian-count",
                cost = cost.to_string(),
                count = payable.len()
            ),
            E::MissingCards { cards } => msg!(
                "errors-missing-cards",
                count = cards.len(),
                cards = cards
                    .iter()
                    .map(|c| c.to_string())
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        }
    }
}

impl InvalidAction {
    /// The refusal in words for a player of `state`, which refused it: with
    /// the names of the objects and players it's about in place of their ids.
    pub fn in_words(&self, state: &GameState) -> String {
        in_words(state, &self.message())
    }
}

/// `message` rendered with the names of the objects and players of `state`
/// it's about in place of their ids.
pub(crate) fn in_words(state: &GameState, message: &Message) -> String {
    let message = message.clone();
    message.with_texts(&|text| named(state, text)).render()
}

/// The name of the object or player whose id `text` is ("#12", "P1").
fn named(state: &GameState, text: &str) -> Option<Arg> {
    if let Some(id) = text.strip_prefix('#').and_then(|n| n.parse().ok()) {
        return Some(object_name(state, ObjectId(id)));
    }
    let player = PlayerId(text.strip_prefix('P')?.parse().ok()?);
    let player = state.players.iter().find(|p| p.id == player)?;
    Some(Arg::PlayerName(player.name.clone()))
}

impl std::fmt::Display for InvalidAction {
    /// The refusal in words.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message().render())
    }
}

impl std::error::Error for InvalidAction {}

/// An object as a refusal names it: its name, "a face-down creature" for a face-down one (rule 708.2),
/// or its id when it no longer exists anywhere.
pub(crate) fn object_name(s: &GameState, id: ObjectId) -> Arg {
    use crate::zone::Zone;
    let Some(o) = s.object(id).or_else(|| s.last_known.get(&id).map(|o| &**o)) else {
        return Arg::Text(id.to_string());
    };
    match (o.face_down, &o.face_down_as, o.zone) {
        (true, Some(_), Zone::Stack) => Arg::Message(msg!("errors-face-down-spell")),
        (true, Some(k), _) if k.is_land() => Arg::Message(msg!("errors-face-down-land")),
        (true, Some(_), _) => Arg::Message(msg!("errors-face-down-creature")),
        (true, None, _) => Arg::Message(msg!("errors-face-down-card")),
        _ => Arg::name(o.card.name.clone()),
    }
}

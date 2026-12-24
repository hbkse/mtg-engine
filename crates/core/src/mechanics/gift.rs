//! Gift (rule 702.174): "Gift a [something]" means "As an additional cost
//! to cast this spell, you may choose an opponent" (702.174a) and, on a
//! permanent, "When this permanent enters, if its gift cost was paid,
//! [effect]", on an instant or sorcery, "If this spell's gift cost was
//! paid, [effect]" (702.174b), the effect depending on the gift
//! (702.174d-h).
//!
//! - The opponent is named in the payment (`AdditionalCost::Gift`),
//!   checked through `mechanics::declared_costs` ([`declared`]); the spell
//!   (and the permanent it becomes) remembers it (`CostsPaid::gift`):
//!   "the chosen player" is `PlayerRef::GiftRecipient`, "if the gift was
//!   promised" `Condition::GiftPromised` (702.174k).
//! - An instant's or sorcery's gift effect happens before its other
//!   instructions (702.174j): extension point
//!   `mechanics::spell_instructions_before` ([`instructions_before`]),
//!   the effect carried by the keyword (`Ability::Gift`); a permanent's is
//!   a triggered ability [`CardDefinition::gift`] adds.
//! - Rule 702.174m: a target of a part that needs the gift promised is
//!   chosen only if it was (`TargetSpec::if_gift_promised`), and one the
//!   promised gift's text replaces ("instead") only if it wasn't
//!   (`TargetSpec::unless_gift_promised`).
//! - Rule 702.174c: the gift's effect is followed by `Effect::GaveGift`,
//!   which records `GameEvent::GaveGift` ("whenever you give a gift",
//!   [`Trigger::gives_gift`]).

use crate::ability::{Ability, Trigger};
use crate::action::{AdditionalCost, Payment};
use crate::card::{CardDefinition, OracleId};
use crate::effect::{Amount, Condition, Effect, PlayerRef};
use crate::error::InvalidAction;
use crate::ids::{ObjectId, PlayerId};
use crate::registry;
use crate::state::GameState;
use serde::{Deserialize, Serialize};

/// The Food token's oracle id (`cards::token_ids::FOOD`; the test suite
/// checks they agree).
pub const FOOD: OracleId = OracleId::from_static("a468338f-635e-4206-89d6-72d723071d45");
/// The Treasure token's oracle id (`cards::token_ids::TREASURE`).
pub const TREASURE: OracleId = OracleId::from_static("3c549374-6c37-42e0-8d88-a8555d46732d");
/// The 1/1 blue Fish token's oracle id (`cards::token_ids::FISH_1_1_BLUE`).
pub const FISH: OracleId = OracleId::from_static("bdb03306-355c-41e5-96bc-f60483e59b2a");

/// The 8/8 blue Octopus token's oracle id (`cards::token_ids::OCTOPUS`).
pub const OCTOPUS: OracleId = OracleId::from_static("0ca71a08-8a2d-4b0a-a174-85cd7d2f36b6");

/// What a gift gives (rules 702.174d-h).
#[derive(
    Copy,
    Clone,
    Debug,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    schemars::JsonSchema,
    mtg_engine_derive::Walk,
)]
pub enum Gift {
    /// Rule 702.174d: "The chosen player creates a Food token."
    Food,
    /// Rule 702.174e: "The chosen player draws a card."
    Card,
    /// Rule 702.174f: "The chosen player creates a tapped 1/1 blue Fish
    /// creature token."
    TappedFish,
    /// Rule 702.174g: "The chosen player takes an extra turn after this
    /// one."
    ExtraTurn,
    /// Rule 702.174h: "The chosen player creates a Treasure token."
    Treasure,
    /// "Gift an Octopus" (rule 702.174a): "The chosen player creates an 8/8
    /// blue Octopus creature token."
    Octopus,
}

impl Gift {
    /// "a Food", "a card", ...: as the keyword names it.
    pub fn name(self) -> &'static str {
        match self {
            Gift::Food => "a Food",
            Gift::Card => "a card",
            Gift::TappedFish => "a tapped Fish",
            Gift::ExtraTurn => "an extra turn",
            Gift::Treasure => "a Treasure",
            Gift::Octopus => "an Octopus",
        }
    }

    /// The gift's effect (rules 702.174d-h), for the chosen player.
    pub fn effect(self) -> Effect {
        let player = PlayerRef::GiftRecipient;
        let token = |id: &OracleId, tapped| Effect::CreateTokens {
            player,
            token: Box::new(registry::token(id).expect("a compiled token")),
            count: Amount::Fixed(1),
            tapped,
            counters: vec![],
            attached_to: None,
        };
        match self {
            Gift::Food => token(&FOOD, false),
            Gift::Card => Effect::DrawCards {
                player,
                count: Amount::Fixed(1),
            },
            Gift::TappedFish => token(&FISH, true),
            Gift::ExtraTurn => Effect::ExtraTurn {
                player,
                rules: vec![],
            },
            Gift::Treasure => token(&TREASURE, false),
            Gift::Octopus => token(&OCTOPUS, false),
        }
    }
}

impl CardDefinition {
    /// "Gift [a something]" (rule 702.174a); on a permanent card, with its
    /// "when this permanent enters, if its gift cost was paid, [effect]"
    /// (702.174b).
    pub fn gift(self, gift: Gift) -> CardDefinition {
        let permanent = self.is_permanent_card();
        // The effect is built with the card (its tokens come from the
        // registry here, not as the spell resolves).
        let card = self.with_ability(Ability::Gift {
            gift,
            effect: Box::new(gift.effect()),
        });
        if !permanent {
            return card;
        }
        card.with_ability(
            Ability::triggered_if(
                Trigger::this_enters(),
                Condition::GiftPromised,
                vec![],
                // Rule 702.174c: its resolving is giving a gift.
                Effect::seq(vec![gift.effect(), Effect::GaveGift]),
            )
            .with_text(&format!(
                "Gift {} (When this permanent enters, if its gift cost was paid, the chosen player gets the gift.)",
                gift.name()
            )),
        )
    }
}

/// Rules 702.174a / 601.2b: the opponent the payment promises the gift to,
/// checked: at most one, an opponent in the game, of a spell with gift.
pub(crate) fn declared(
    s: &GameState,
    player: PlayerId,
    abilities: &[Ability],
    payment: &Payment,
) -> Result<Option<PlayerId>, InvalidAction> {
    let named: Vec<PlayerId> = payment
        .additional
        .iter()
        .filter_map(|c| match c {
            AdditionalCost::Gift(p) => Some(*p),
            _ => None,
        })
        .collect();
    let bad = |reason: crate::i18n::Message| Err(InvalidAction::CannotPayCost { reason });
    match named.as_slice() {
        [] => Ok(None),
        [_] if !abilities.iter().any(|a| matches!(a, Ability::Gift { .. })) => {
            bad(crate::i18n::msg!("errors-no-gift"))
        }
        [p] if s.opponents(player).contains(p) => Ok(Some(*p)),
        [_] => bad(crate::i18n::msg!("errors-gift-opponent")),
        _ => bad(crate::i18n::msg!("errors-gift-one-opponent")),
    }
}

/// Rule 702.174j: an instant's or sorcery's gift effect, before its other
/// instructions, if the gift was promised; nothing if the spell has no gift.
pub(crate) fn instructions_before(
    s: &GameState,
    spell: ObjectId,
    card: &CardDefinition,
) -> Vec<Effect> {
    let promised = s.object(spell).is_some_and(|o| o.costs_paid.gift.is_some());
    if !promised {
        return vec![];
    }
    card.abilities
        .iter()
        .filter_map(|a| match a {
            // Rule 702.174c: the spell resolving gives the gift.
            Ability::Gift { effect, .. } => {
                Some(Effect::seq(vec![(**effect).clone(), Effect::GaveGift]))
            }
            _ => None,
        })
        .collect()
}

impl Trigger {
    /// "Whenever [who] give(s) a gift" (rule 702.174c).
    pub fn gives_gift(who: crate::ability::Who) -> Trigger {
        Trigger::On(crate::event::EventFilter::new(crate::event::EventKind::GaveGift).by(who))
    }
}

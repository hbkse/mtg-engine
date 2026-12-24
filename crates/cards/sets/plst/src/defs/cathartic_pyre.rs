use crate::helpers::*;
use crate::ids::CATHARTIC_PYRE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Cathartic Pyre: Choose one —
// • Cathartic Pyre deals 3 damage to target creature or planeswalker.
// • Discard up to two cards, then draw that many cards.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CATHARTIC_PYRE, "Cathartic Pyre", "{1}{R}").modal(vec![
        (
            vec![TargetSpec::object(creature_or_planeswalker())],
            Effect::damage(3, 0),
        ),
        (
            vec![],
            Effect::seq(vec![
                Effect::DiscardAnyNumber {
                    player: PlayerRef::Controller,
                    max: Some(Amount::Fixed(2)),
                }
                .named("discarded"),
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::named("discarded"),
                },
            ]),
        ),
    ])
}

use crate::helpers::*;
use crate::ids::MASTERY_OF_THE_UNSEEN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind};

// Mastery of the Unseen: Whenever a permanent you control is turned face up, you gain 1 life for each creature you control.
// {3}{W}: Manifest the top card of your library. (Put it onto the battlefield face down as a 2/2 creature. Turn it face up any time for its mana cost if it's a creature card.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MASTERY_OF_THE_UNSEEN, "Mastery of the Unseen", "{1}{W}")
        .with_ability(
            Ability::triggered(
                Trigger::On(
                    EventFilter::new(EventKind::TurnedFaceUp)
                        .object(mtg_engine_core::target::ObjectFilter::permanent().you_control()),
                ),
                vec![],
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: count(creatures_you_control()),
                },
            )
            .with_text("Whenever a permanent you control is turned face up, you gain 1 life for each creature you control."),
        )
        .with_ability(
            Ability::activated(vec![mana("{3}{W}")], vec![], Effect::manifest_top(1))
                .with_text("{3}{W}: Manifest the top card of your library."),
        )
}

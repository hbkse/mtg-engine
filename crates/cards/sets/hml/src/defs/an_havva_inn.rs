use crate::helpers::*;
use crate::ids::AN_HAVVA_INN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// An-Havva Inn: You gain X plus 1 life, where X is the number of green creatures on the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(AN_HAVVA_INN, "An-Havva Inn", "{1}{G}{G}").spell(
        vec![],
        Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::Plus(
                Box::new(count(ObjectFilter::creature().color(Color::Green))),
                1,
            ),
        },
    )
}

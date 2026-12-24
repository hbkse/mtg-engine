use crate::helpers::*;
use crate::ids::LANDBIND_RITUAL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Landbind Ritual: You gain 2 life for each Plains you control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(LANDBIND_RITUAL, "Landbind Ritual", "{3}{W}{W}").spell(
        vec![],
        Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::Scaled(
                Box::new(count(
                    ObjectFilter::permanent().subtype("Plains").you_control(),
                )),
                2,
            ),
        },
    )
}

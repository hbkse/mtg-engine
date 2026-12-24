use crate::helpers::*;
use crate::ids::EMPRESS_GALINA;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::Supertype;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Empress Galina: {U}{U}, {T}: Gain control of target legendary permanent. (This effect lasts indefinitely.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(EMPRESS_GALINA, "Empress Galina", "{3}{U}{U}", &["Merfolk", "Noble"], 1, 3)
        .legendary()
        .with_ability(
            Ability::activated(
                vec![mana("{U}{U}"), Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::permanent().supertype(Supertype::Legendary),
                )],
                Effect::GainControl {
                    what: Objects::Target(0),
                    player: PlayerRef::Controller,
                    until_end_of_turn: false,
                },
            )
            .with_text("{U}{U}, {T}: Gain control of target legendary permanent. (This effect lasts indefinitely.)"),
        )
}

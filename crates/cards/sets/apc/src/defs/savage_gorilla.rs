use crate::helpers::*;
use crate::ids::SAVAGE_GORILLA;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Savage Gorilla: {U}{B}, {T}, Sacrifice this creature: Target creature gets -3/-3 until end of turn. Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SAVAGE_GORILLA, "Savage Gorilla", "{4}{G}", &["Ape"], 3, 3).with_ability(
        Ability::activated(
            vec![mana("{U}{B}"), Cost::Tap, Cost::SacrificeThis],
            vec![TargetSpec::creature()],
            Effect::seq(vec![Effect::pump(0, -3, -3), Effect::draw(1)]),
        )
        .with_text("{U}{B}, {T}, Sacrifice this creature: Target creature gets -3/-3 until end of turn. Draw a card."),
    )
}

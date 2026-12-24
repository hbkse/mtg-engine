use crate::helpers::*;
use crate::ids::EXECUTIONERS_CAPSULE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Executioner's Capsule: {1}{B}, {T}, Sacrifice this artifact: Destroy target nonblack creature.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(EXECUTIONERS_CAPSULE, "Executioner's Capsule", "{B}").with_ability(
        Ability::activated(
            vec![mana("{1}{B}"), Cost::Tap, Cost::SacrificeThis],
            vec![TargetSpec::object(
                ObjectFilter::creature().not_color(Color::Black),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{1}{B}, {T}, Sacrifice this artifact: Destroy target nonblack creature."),
    )
}

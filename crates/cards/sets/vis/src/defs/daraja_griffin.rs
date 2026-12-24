use crate::ids::DARAJA_GRIFFIN;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Daraja Griffin: Flying
// Sacrifice this creature: Destroy target black creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DARAJA_GRIFFIN,
        "Daraja Griffin",
        "{3}{W}",
        &["Griffin"],
        2,
        2,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![TargetSpec::object(
                ObjectFilter::creature().color(Color::Black),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("Sacrifice this creature: Destroy target black creature."),
    )
}

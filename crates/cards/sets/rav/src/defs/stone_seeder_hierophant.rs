use crate::helpers::*;
use crate::ids::STONE_SEEDER_HIEROPHANT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Stone-Seeder Hierophant: Landfall — Whenever a land you control enters, untap this creature.
// {T}: Untap target land.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STONE_SEEDER_HIEROPHANT,
        "Stone-Seeder Hierophant",
        "{2}{G}{G}",
        &["Human", "Druid"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(landfall(), vec![], Effect::Untap(Objects::This))
            .with_text("Landfall — Whenever a land you control enters, untap this creature."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Land),
            )],
            Effect::Untap(Objects::Target(0)),
        )
        .with_text("{T}: Untap target land."),
    )
}

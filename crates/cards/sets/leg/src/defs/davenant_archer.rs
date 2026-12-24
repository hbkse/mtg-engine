use crate::ids::DAVENANT_ARCHER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// D'Avenant Archer: {T}: This creature deals 1 damage to target attacking or blocking creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DAVENANT_ARCHER,
        "D'Avenant Archer",
        "{2}{W}",
        &["Human", "Soldier", "Archer"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::creature().in_combat())],
            Effect::damage(1, 0),
        )
        .with_text("{T}: This creature deals 1 damage to target attacking or blocking creature."),
    )
}

use crate::ids::ELITE_ARCHERS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Elite Archers: {T}: This creature deals 3 damage to target attacking or blocking creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELITE_ARCHERS,
        "Elite Archers",
        "{5}{W}",
        &["Human", "Soldier", "Archer"],
        3,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::creature().in_combat())],
            Effect::damage(3, 0),
        )
        .with_text("{T}: This creature deals 3 damage to target attacking or blocking creature."),
    )
}

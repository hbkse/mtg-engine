use crate::ids::CROSSBOW_INFANTRY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Crossbow Infantry: {T}: This creature deals 1 damage to target attacking or blocking creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CROSSBOW_INFANTRY,
        "Crossbow Infantry",
        "{1}{W}",
        &["Human", "Soldier", "Archer"],
        1,
        1,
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

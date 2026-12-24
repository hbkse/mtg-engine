use crate::ids::HEAVY_BALLISTA;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Heavy Ballista: {T}: This creature deals 2 damage to target attacking or blocking creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HEAVY_BALLISTA,
        "Heavy Ballista",
        "{3}{W}",
        &["Human", "Soldier"],
        2,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::creature().in_combat())],
            Effect::damage(2, 0),
        )
        .with_text("{T}: This creature deals 2 damage to target attacking or blocking creature."),
    )
}

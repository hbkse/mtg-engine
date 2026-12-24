use crate::ids::LADY_CALERIA;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Lady Caleria: {T}: Lady Caleria deals 3 damage to target attacking or blocking creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LADY_CALERIA,
        "Lady Caleria",
        "{3}{G}{G}{W}{W}",
        &["Elf", "Archer"],
        3,
        6,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::creature().in_combat())],
            Effect::damage(3, 0),
        )
        .with_text("{T}: Lady Caleria deals 3 damage to target attacking or blocking creature."),
    )
}

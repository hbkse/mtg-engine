use crate::helpers::*;
use crate::ids::GODOS_IRREGULARS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Godo's Irregulars: {R}: This creature deals 1 damage to target creature blocking it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GODOS_IRREGULARS,
        "Godo's Irregulars",
        "{R}",
        &["Human", "Warrior"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}")],
            vec![TargetSpec::object(
                ObjectFilter::creature().blocking(ObjectFilter::attached_self()),
            )],
            Effect::damage(1, 0),
        )
        .with_text("{R}: This creature deals 1 damage to target creature blocking it."),
    )
}

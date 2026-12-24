use crate::helpers::*;
use crate::ids::VALAKUT_INVOKER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Valakut Invoker: {8}: This creature deals 3 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VALAKUT_INVOKER,
        "Valakut Invoker",
        "{2}{R}",
        &["Human", "Shaman"],
        2,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{8}")],
            vec![TargetSpec::any_target()],
            Effect::damage(3, 0),
        )
        .with_text("{8}: This creature deals 3 damage to any target."),
    )
}

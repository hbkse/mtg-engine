use crate::ids::BOGARDAN_FIREFIEND;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Bogardan Firefiend: When this creature dies, it deals 2 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BOGARDAN_FIREFIEND,
        "Bogardan Firefiend",
        "{2}{R}",
        &["Elemental", "Spirit"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::creature()],
            Effect::damage(2, 0),
        )
        .with_text("When this creature dies, it deals 2 damage to target creature."),
    )
}

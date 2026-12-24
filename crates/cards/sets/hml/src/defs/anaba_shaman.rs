use crate::helpers::*;
use crate::ids::ANABA_SHAMAN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Anaba Shaman: {R}, {T}: This creature deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANABA_SHAMAN,
        "Anaba Shaman",
        "{3}{R}",
        &["Minotaur", "Shaman"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}"), Cost::Tap],
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text("{R}, {T}: This creature deals 1 damage to any target."),
    )
}

use crate::helpers::*;
use crate::ids::TYRANT_OF_KHER_RIDGES;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Tyrant of Kher Ridges: Flying
// When this creature enters, it deals 4 damage to any target.
// {R}: This creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TYRANT_OF_KHER_RIDGES,
        "Tyrant of Kher Ridges",
        "{4}{R}{R}",
        &["Dragon"],
        4,
        5,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            mtg_engine_core::ability::Trigger::this_enters(),
            vec![TargetSpec::any_target()],
            Effect::damage(4, 0),
        )
        .with_text("When this creature enters, it deals 4 damage to any target."),
    )
    .with_ability(
        Ability::activated(vec![mana("{R}")], vec![], Effect::pump_self(1, 0))
            .with_text("{R}: This creature gets +1/+0 until end of turn."),
    )
}

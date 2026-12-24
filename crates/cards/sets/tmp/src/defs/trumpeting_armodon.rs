use crate::helpers::*;
use crate::ids::TRUMPETING_ARMODON;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Trumpeting Armodon: {1}{G}: Target creature blocks this creature this turn if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TRUMPETING_ARMODON,
        "Trumpeting Armodon",
        "{3}{G}",
        &["Elephant"],
        3,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{G}")],
            vec![TargetSpec::creature()],
            Effect::must_block(Objects::Target(0), Objects::This),
        )
        .with_text("{1}{G}: Target creature blocks this creature this turn if able."),
    )
}

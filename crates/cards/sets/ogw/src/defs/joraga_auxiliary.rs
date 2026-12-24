use crate::helpers::*;
use crate::ids::JORAGA_AUXILIARY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Joraga Auxiliary: {4}{G}{W}: Support 2. (Put a +1/+1 counter on each of up to two other target creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JORAGA_AUXILIARY,
        "Joraga Auxiliary",
        "{1}{G}{W}",
        &["Elf", "Soldier", "Ally"],
        2,
        3,
    )
    // Rule 701.41a: on a permanent, "other" target creatures.
    .with_ability(
        Ability::activated(
            vec![mana("{4}{G}{W}")],
            TargetSpec::support(2, true),
            Effect::support(2),
        )
        .with_text("{4}{G}{W}: Support 2."),
    )
}

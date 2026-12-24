use crate::helpers::*;
use crate::ids::DAILY_REGIMEN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Daily Regimen: Enchant creature
// {1}{W}: Put a +1/+1 counter on enchanted creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        DAILY_REGIMEN,
        "Daily Regimen",
        "{W}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}")],
            vec![],
            plus_one_counter(Objects::Attached),
        )
        .with_text("{1}{W}: Put a +1/+1 counter on enchanted creature."),
    )
}

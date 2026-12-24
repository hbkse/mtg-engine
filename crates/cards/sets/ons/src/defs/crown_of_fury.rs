use crate::helpers::*;
use crate::ids::CROWN_OF_FURY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Crown of Fury: Enchant creature
// Enchanted creature gets +1/+0 and has first strike.
// Sacrifice this Aura: Enchanted creature and other creatures that share a creature type with it get +1/+0 and gain first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CROWN_OF_FURY,
        "Crown of Fury",
        "{1}{R}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 0))
    .with_ability(Ability::grant(
        ObjectFilter::attached(),
        Keyword::FirstStrike,
    ))
    .with_ability(crown(
        |them| pump_and_grant(them, 1, 0, Keyword::FirstStrike),
        "Sacrifice this Aura: Enchanted creature and other creatures that share a creature type with it get +1/+0 and gain first strike until end of turn.",
    ))
}

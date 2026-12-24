use crate::ids::ASHAS_FAVOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Asha's Favor: Enchant creature
// Enchanted creature has flying, first strike, and vigilance.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        ASHAS_FAVOR,
        "Asha's Favor",
        "{2}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Flying))
    .with_ability(Ability::grant(
        ObjectFilter::attached(),
        Keyword::FirstStrike,
    ))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Vigilance))
}

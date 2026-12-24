use crate::ids::ZEPHYR_NET;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Zephyr Net: Enchant creature
// Enchanted creature has defender and flying.
pub fn card() -> CardDefinition {
    CardDefinition::aura(ZEPHYR_NET, "Zephyr Net", "{1}{U}", ObjectFilter::creature())
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Defender))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Flying))
}

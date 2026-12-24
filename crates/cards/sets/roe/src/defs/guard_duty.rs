use crate::ids::GUARD_DUTY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Guard Duty: Enchant creature
// Enchanted creature has defender.
pub fn card() -> CardDefinition {
    CardDefinition::aura(GUARD_DUTY, "Guard Duty", "{W}", ObjectFilter::creature())
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Defender))
}

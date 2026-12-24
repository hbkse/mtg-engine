use crate::ids::VIGILANCE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword::Vigilance;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Vigilance: Enchant creature
// Enchanted creature has vigilance. (Attacking doesn't cause it to tap.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(VIGILANCE, "Vigilance", "{W}", ObjectFilter::creature())
        .with_ability(Ability::grant(ObjectFilter::attached(), Vigilance))
}

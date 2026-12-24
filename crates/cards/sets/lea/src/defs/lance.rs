use crate::ids::LANCE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Lance: Enchant creature
// Enchanted creature has first strike.
pub fn card() -> CardDefinition {
    CardDefinition::aura(LANCE, "Lance", "{W}", ObjectFilter::creature()).with_ability(
        Ability::grant(ObjectFilter::attached(), Keyword::FirstStrike),
    )
}

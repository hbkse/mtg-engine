use crate::ids::BURROWING;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Burrowing: Enchant creature
// Enchanted creature has mountainwalk. (It can't be blocked as long as defending player controls a Mountain.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(BURROWING, "Burrowing", "{R}", ObjectFilter::creature()).with_ability(
        Ability::grant(ObjectFilter::attached(), Keyword::Mountainwalk),
    )
}

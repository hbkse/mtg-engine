use crate::ids::WEB;
use mtg_engine_core::ability::{Ability, Keyword::Reach};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Web: Enchant creature (Target a creature as you cast this. This card enters attached to that creature.)
// Enchanted creature gets +0/+2 and has reach. (It can block creatures with flying.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(WEB, "Web", "{G}", ObjectFilter::creature())
        .with_ability(Ability::anthem(ObjectFilter::attached(), 0, 2))
        .with_ability(Ability::grant(ObjectFilter::attached(), Reach))
}

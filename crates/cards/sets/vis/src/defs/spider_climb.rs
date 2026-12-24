use crate::helpers::*;
use crate::ids::SPIDER_CLIMB;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Spider Climb: You may cast this spell as though it had flash. If you cast it any time a sorcery couldn't have been cast, the controller of the permanent it becomes sacrifices it at the beginning of the next cleanup step.
// Enchant creature
// Enchanted creature gets +0/+3 and has reach. (It can block creatures with flying.)
pub fn card() -> CardDefinition {
    flash_until_cleanup(CardDefinition::aura(
        SPIDER_CLIMB,
        "Spider Climb",
        "{G}",
        ObjectFilter::creature(),
    ))
    .with_ability(Ability::anthem(ObjectFilter::attached(), 0, 3))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Reach))
}

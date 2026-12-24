use crate::helpers::*;
use crate::ids::LIGHTNING_REFLEXES;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Lightning Reflexes: You may cast this spell as though it had flash. If you cast it any time a sorcery couldn't have been cast, the controller of the permanent it becomes sacrifices it at the beginning of the next cleanup step.
// Enchant creature
// Enchanted creature gets +1/+0 and has first strike.
pub fn card() -> CardDefinition {
    flash_until_cleanup(CardDefinition::aura(
        LIGHTNING_REFLEXES,
        "Lightning Reflexes",
        "{1}{R}",
        ObjectFilter::creature(),
    ))
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 0))
    .with_ability(Ability::grant(
        ObjectFilter::attached(),
        Keyword::FirstStrike,
    ))
}

use crate::ids::IMPOSING_VISAGE;
use mtg_engine_core::ability::{Ability, Keyword::Menace};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Imposing Visage: Enchant creature
// Enchanted creature has menace. (It can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        IMPOSING_VISAGE,
        "Imposing Visage",
        "{R}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::grant(ObjectFilter::attached(), Menace))
}

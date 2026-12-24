use crate::ids::GRUESOME_DEFORMITY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Gruesome Deformity: Enchant creature
// Enchanted creature has intimidate. (It can't be blocked except by artifact creatures and/or creatures that share a color with it.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        GRUESOME_DEFORMITY,
        "Gruesome Deformity",
        "{B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::grant(
        ObjectFilter::attached(),
        Keyword::Intimidate,
    ))
}

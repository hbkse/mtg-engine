use crate::ids::TIGER_CLAWS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Tiger Claws: Flash
// Enchant creature
// Enchanted creature gets +1/+1 and has trample.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        TIGER_CLAWS,
        "Tiger Claws",
        "{2}{G}",
        ObjectFilter::creature(),
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Trample))
}

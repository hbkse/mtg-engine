use crate::ids::CURSED_FLESH;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Cursed Flesh: Enchant creature
// Enchanted creature gets -1/-1 and has fear.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CURSED_FLESH,
        "Cursed Flesh",
        "{B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), -1, -1))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(Ability::Keyword(Keyword::Fear)),
    }))
}

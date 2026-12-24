use crate::ids::CLOAK_OF_MISTS;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Cloak of Mists: Enchant creature
// Enchanted creature can't be blocked.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CLOAK_OF_MISTS,
        "Cloak of Mists",
        "{1}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::CantBeBlocked,
    }))
}

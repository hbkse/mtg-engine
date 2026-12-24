use crate::ids::TRICKS_OF_THE_TRADE;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Tricks of the Trade: Enchant creature
// Enchanted creature gets +2/+0 and can't be blocked.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        TRICKS_OF_THE_TRADE,
        "Tricks of the Trade",
        "{3}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 0))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::CantBeBlocked,
    }))
}

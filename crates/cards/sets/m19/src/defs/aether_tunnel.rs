use crate::ids::AETHER_TUNNEL;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Aether Tunnel: Enchant creature
// Enchanted creature gets +1/+0 and can't be blocked.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        AETHER_TUNNEL,
        "Aether Tunnel",
        "{1}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 0))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::CantBeBlocked,
    }))
}

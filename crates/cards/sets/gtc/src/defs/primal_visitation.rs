use crate::ids::PRIMAL_VISITATION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Primal Visitation: Enchant creature
// Enchanted creature gets +3/+3 and has haste.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        PRIMAL_VISITATION,
        "Primal Visitation",
        "{3}{R}{G}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 3))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Haste))
}

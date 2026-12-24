use crate::ids::ENFEEBLEMENT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Enfeeblement: Enchant creature (Target a creature as you cast this. This card enters attached to that creature.)
// Enchanted creature gets -2/-2.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        ENFEEBLEMENT,
        "Enfeeblement",
        "{B}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), -2, -2))
}

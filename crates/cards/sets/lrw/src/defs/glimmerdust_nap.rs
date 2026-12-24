use crate::ids::GLIMMERDUST_NAP;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Glimmerdust Nap: Enchant tapped creature
// Enchanted creature doesn't untap during its controller's untap step.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        GLIMMERDUST_NAP,
        "Glimmerdust Nap",
        "{2}{U}",
        ObjectFilter::creature().tapped(true),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::DoesntUntap,
    }))
}

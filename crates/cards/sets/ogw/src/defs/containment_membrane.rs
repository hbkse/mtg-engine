use crate::ids::CONTAINMENT_MEMBRANE;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Containment Membrane: Surge {U} (You may cast this spell for its surge cost if you or a teammate has cast another spell this turn.)
// Enchant creature
// Enchanted creature doesn't untap during its controller's untap step.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CONTAINMENT_MEMBRANE,
        "Containment Membrane",
        "{2}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::surge("{U}"))
    // Rule 502.3.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::DoesntUntap,
    }))
}

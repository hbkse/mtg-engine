use crate::ids::MEEKSTONE;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Meekstone: Creatures with power 3 or greater don't untap during their controllers' untap steps.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MEEKSTONE, "Meekstone", "{1}").with_ability(Ability::Static(
        StaticAbility::Restriction {
            filter: ObjectFilter::creature().min_power(3),
            restriction: Restriction::DoesntUntap,
        },
    ))
}

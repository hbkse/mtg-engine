use crate::ids::CHOKE;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Choke: Islands don't untap during their controllers' untap steps.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CHOKE, "Choke", "{2}{G}").with_ability(Ability::Static(
        StaticAbility::Restriction {
            filter: ObjectFilter::permanent().subtype("Island"),
            restriction: Restriction::DoesntUntap,
        },
    ))
}

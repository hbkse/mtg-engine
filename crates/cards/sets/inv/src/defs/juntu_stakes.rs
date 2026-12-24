use crate::ids::JUNTU_STAKES;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Juntu Stakes: Creatures with power 1 or less don't untap during their controllers' untap steps.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(JUNTU_STAKES, "Juntu Stakes", "{2}").with_ability(Ability::Static(
        StaticAbility::Restriction {
            filter: ObjectFilter::creature().max_power(1),
            restriction: Restriction::DoesntUntap,
        },
    ))
}

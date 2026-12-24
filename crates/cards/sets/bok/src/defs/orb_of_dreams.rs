use crate::ids::ORB_OF_DREAMS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Orb of Dreams: Permanents enter tapped.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ORB_OF_DREAMS, "Orb of Dreams", "{3}").with_ability(Ability::Static(
        StaticAbility::EntersTapped {
            filter: ObjectFilter::permanent(),
        },
    ))
}

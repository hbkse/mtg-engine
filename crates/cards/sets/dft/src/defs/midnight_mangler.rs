use crate::ids::MIDNIGHT_MANGLER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Condition};
use mtg_engine_core::target::ObjectFilter;

// Midnight Mangler: During turns other than yours, this Vehicle is an artifact creature.
// Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MIDNIGHT_MANGLER, "Midnight Mangler", "{1}{U}")
        .with_subtypes(&["Vehicle"])
        .with_pt(3, 3)
        .with_ability(Ability::as_long_as(
            Condition::Not(Box::new(Condition::YourTurn)),
            StaticAbility::SetCharacteristics {
                filter: ObjectFilter::attached_self(),
                changes: CharacteristicChanges {
                    add_types: vec![CardType::Creature],
                    ..Default::default()
                },
            },
        ))
        .with_ability(Ability::crew(2))
}

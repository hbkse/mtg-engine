use crate::helpers::*;
use crate::ids::GROND_THE_GATEBREAKER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Condition};
use mtg_engine_core::target::ObjectFilter;

// Grond, the Gatebreaker: Trample
// As long as it's your turn and you control an Army, Grond is an artifact creature.
// Crew 3 (Tap any number of creatures you control with total power 3 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(GROND_THE_GATEBREAKER, "Grond, the Gatebreaker", "{3}{B}")
        .legendary()
        .with_subtypes(&["Vehicle"])
        .with_pt(5, 5)
        .with_keywords(&[Keyword::Trample])
        // Rule 205.1b: an artifact creature keeps its other types.
        .with_ability(self_static(
            Condition::All(vec![
                Condition::YourTurn,
                control_at_least(ObjectFilter::permanent().subtype("Army"), 1),
            ]),
            StaticAbility::SetCharacteristics {
                filter: ObjectFilter::attached_self(),
                changes: CharacteristicChanges {
                    add_types: vec![CardType::Creature],
                    ..Default::default()
                },
            },
        ))
        .with_ability(Ability::crew(3))
}

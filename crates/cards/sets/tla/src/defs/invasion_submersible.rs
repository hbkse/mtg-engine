use crate::ids::INVASION_SUBMERSIBLE;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Invasion Submersible: When this Vehicle enters, return up to one other target nonland permanent to its owner's hand.
// Exhaust — Waterbend {3}: This Vehicle becomes an artifact creature. Put three +1/+1 counters on it. (While paying a waterbend cost, you can tap your artifacts and creatures to help. Each one pays for {1}. Activate each exhaust ability only once.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(INVASION_SUBMERSIBLE, "Invasion Submersible", "{2}{U}")
        .with_subtypes(&["Vehicle"])
        .with_pt(0, 0)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(ObjectFilter::permanent().not_type(Land).other()).optional()],
                Effect::ReturnToHand(Objects::Target(0)),
            )
            .with_text("When this Vehicle enters, return up to one other target nonland permanent to its owner's hand."),
        )
        .with_ability(
            Ability::exhaust(
                vec![Cost::waterbend("{3}")],
                vec![],
                Effect::seq(vec![
                    // Rule 611.2a: no duration stated, so it lasts until
                    // the Vehicle leaves the battlefield (400.7); 205.1b:
                    // an "artifact creature" keeps its other types.
                    Effect::Continuous {
                        what: Objects::This,
                        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            add_types: vec![Creature],
                            ..Default::default()
                        }),
                        until_end_of_turn: false,
                    },
                    Effect::PutCounters {
                        on: Objects::This,
                        counter: CounterKind::PlusOnePlusOne,
                        count: 3.into(),
                    },
                ]),
                false,
            )
            .with_text("Exhaust — Waterbend {3}: This Vehicle becomes an artifact creature. Put three +1/+1 counters on it."),
        )
}

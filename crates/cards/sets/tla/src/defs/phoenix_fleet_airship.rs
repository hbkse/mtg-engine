use crate::helpers::*;
use crate::ids::PHOENIX_FLEET_AIRSHIP;
use mtg_engine_core::ability::{Ability, Keyword::Flying, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType::Creature};
use mtg_engine_core::effect::{CharacteristicChanges, Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;

// Phoenix Fleet Airship: Flying
// At the beginning of your end step, if you sacrificed a permanent this turn, create a token that's a copy of this Vehicle.
// As long as you control eight or more permanents named Phoenix Fleet Airship, this Vehicle is an artifact creature.
// Crew 1
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PHOENIX_FLEET_AIRSHIP, "Phoenix Fleet Airship", "{2}{B}{B}")
        .with_subtypes(&["Vehicle"])
        .with_pt(4, 4)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::triggered_if(
                Trigger::your_end_step(),
                Condition::happened_this_turn(
                    EventFilter::new(EventKind::Sacrificed).by(Who::You),
                ),
                vec![],
                Effect::CreateTokenCopies {
                    attached_to: None,
                    of: Objects::This,
                    count: 1.into(),
                    extra: vec![],
                    extra_subtypes: vec![],
                    player: None,
                    except: Default::default(),
                    tapped: false,
},
            )
            .with_text("At the beginning of your end step, if you sacrificed a permanent this turn, create a token that's a copy of this Vehicle."),
        )
        // Rule 205.1b: an artifact creature keeps its other types.
        .with_ability(self_static(
            control_at_least(
                ObjectFilter::permanent().named("Phoenix Fleet Airship"),
                8,
            ),
            StaticAbility::SetCharacteristics {
                filter: ObjectFilter::attached_self(),
                changes: CharacteristicChanges {
                    add_types: vec![Creature],
                    ..Default::default()
                },
            },
        ))
        .with_ability(Ability::crew(1))
}

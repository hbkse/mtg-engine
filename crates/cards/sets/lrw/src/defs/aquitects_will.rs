use crate::helpers::*;
use crate::ids::AQUITECTS_WILL;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, ForAsLongAs, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Aquitect's Will: Put a flood counter on target land. That land is an Island in addition to its other types for as long as it has a flood counter on it. If you control a Merfolk, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(AQUITECTS_WILL, "Aquitect's Will", "{U}")
        .also_type(CardType::Kindred)
        .with_subtypes(&["Merfolk"])
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Land),
            )],
            Effect::seq(vec![
                put_counters(Objects::Target(0), named("flood"), 1),
                // Rule 611.2b: for as long as it has a flood counter.
                Effect::ForAsLongAs {
                    condition: ForAsLongAs::Matches {
                        what: Objects::Target(0),
                        filter: ObjectFilter::in_zone(FilterZone::Battlefield)
                            .with_counter(named("flood")),
                    },
                    effect: Box::new(Effect::Continuous {
                        what: Objects::Target(0),
                        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            add_subtypes: vec!["Island".to_string()],
                            ..Default::default()
                        }),
                        until_end_of_turn: true,
                    }),
                },
                Effect::when(
                    you_control_one(ObjectFilter::permanent().subtype("Merfolk")),
                    Effect::draw(1),
                ),
            ]),
        )
}

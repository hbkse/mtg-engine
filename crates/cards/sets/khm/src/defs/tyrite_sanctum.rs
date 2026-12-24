use crate::helpers::*;
use crate::ids::TYRITE_SANCTUM;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::ManaType::Colorless;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tyrite Sanctum: {T}: Add {C}.
// {2}, {T}: Target legendary creature becomes a God in addition to its other types. Put a +1/+1 counter on it.
// {4}, {T}, Sacrifice this land: Put an indestructible counter on target God.
pub fn card() -> CardDefinition {
    CardDefinition::land(TYRITE_SANCTUM, "Tyrite Sanctum")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::creature().supertype(Supertype::Legendary),
                )],
                Effect::seq(vec![
                    // Rule 611.2a: no duration stated, so it lasts indefinitely.
                    Effect::Continuous {
                        what: Objects::Target(0),
                        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            add_subtypes: vec!["God".into()],
                            ..Default::default()
                        }),
                        until_end_of_turn: false,
                    },
                    put_counters(Objects::Target(0), CounterKind::PlusOnePlusOne, 1),
                ]),
            )
            .with_text("{2}, {T}: Target legendary creature becomes a God in addition to its other types. Put a +1/+1 counter on it."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{4}"), Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::object(ObjectFilter::permanent().subtype("God"))],
                put_counters(Objects::Target(0), named("indestructible"), 1),
            )
            .with_text("{4}, {T}, Sacrifice this land: Put an indestructible counter on target God."),
        )
}

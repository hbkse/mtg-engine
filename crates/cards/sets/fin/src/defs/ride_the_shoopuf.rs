use crate::helpers::*;
use crate::ids::RIDE_THE_SHOOPUF;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Ride the Shoopuf: Landfall — Whenever a land you control enters, put a +1/+1 counter on target creature you control.
// {5}{G}{G}: This enchantment becomes a 7/7 Beast creature in addition to its other types.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(RIDE_THE_SHOOPUF, "Ride the Shoopuf", "{1}{G}")
        .with_ability(
            Ability::triggered(
                landfall(),
                vec![TargetSpec::creature().you_control()],
                put_counters(Objects::Target(0), CounterKind::PlusOnePlusOne, 1),
            )
            .with_text("Landfall — Whenever a land you control enters, put a +1/+1 counter on target creature you control."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{5}{G}{G}")],
                vec![],
                // Rule 611.2a: no duration, so it lasts indefinitely.
                Effect::Continuous {
                    what: Objects::This,
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        add_subtypes: vec!["Beast".into()],
                        set_base_pt: Some((7, 7)),
                        ..Default::default()
                    }),
                    until_end_of_turn: false,
                },
            )
            .with_text("{5}{G}{G}: This enchantment becomes a 7/7 Beast creature in addition to its other types."),
        )
}

use crate::helpers::*;
use crate::ids::FLOODCHASER;
use mtg_engine_core::ability::{Ability, Cost, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Floodchaser: This creature enters with six +1/+1 counters on it.
// This creature can't attack unless defending player controls an Island.
// {U}, Remove a +1/+1 counter from this creature: Target land becomes an Island until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FLOODCHASER, "Floodchaser", "{5}{U}", &["Elemental"], 0, 0)
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(6),
            condition: None,
        }))
        // Rule 508.1c.
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::cant_attack_unless_defending_player_controls(
                ObjectFilter::permanent().subtype("Island"),
            ),
        }))
        .with_ability(
            Ability::activated(
                vec![
                    mana("{U}"),
                    Cost::remove_counters_from(ObjectFilter::attached_self(), CounterKind::PlusOnePlusOne, 1),
                ],
                vec![TargetSpec::object(
                    ObjectFilter::permanent().with_type(CardType::Land),
                )],
                // Rule 305.7: its land types become Island.
                Effect::Continuous {
                    what: Objects::Target(0),
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        set_subtypes: Some(vec!["Island".to_string()]),
                        ..Default::default()
                    }),
                    until_end_of_turn: true,
                },
            )
            .with_text("{U}, Remove a +1/+1 counter from this creature: Target land becomes an Island until end of turn."),
        )
}

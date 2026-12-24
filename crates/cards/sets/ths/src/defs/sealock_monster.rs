use crate::ids::SEALOCK_MONSTER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sealock Monster: This creature can't attack unless defending player controls an Island.
// {5}{U}{U}: Monstrosity 3. (If this creature isn't monstrous, put three +1/+1 counters on it and it becomes monstrous.)
// When this creature becomes monstrous, target land becomes an Island in addition to its other types.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SEALOCK_MONSTER,
        "Sealock Monster",
        "{3}{U}{U}",
        &["Octopus"],
        5,
        5,
    )
    // Rule 508.1c.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::cant_attack_unless_defending_player_controls(
            ObjectFilter::permanent().subtype("Island"),
        ),
    }))
    .with_ability(Ability::monstrosity(3, "{5}{U}{U}"))
    .with_ability(
        Ability::triggered(
            Trigger::becomes_monstrous(ObjectFilter::attached_self()),
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Land),
            )],
            // Rule 205.1b: a subtype in addition to its other types, no duration.
            Effect::Continuous {
                what: Objects::Target(0),
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_subtypes: vec!["Island".into()],
                    ..Default::default()
                }),
                until_end_of_turn: false,
            },
        )
        .with_text("When this creature becomes monstrous, target land becomes an Island in addition to its other types."),
    )
}

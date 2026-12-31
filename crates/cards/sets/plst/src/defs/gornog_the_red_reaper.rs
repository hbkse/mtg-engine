use crate::helpers::*;
use crate::ids::GORNOG_THE_RED_REAPER;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Gornog, the Red Reaper: Haste
// Cowards can't block Warriors.
// Whenever one or more Warriors you control attack a player, target creature that player controls becomes a Coward.
// Attacking Warriors you control get +X/+0, where X is the number of Cowards your opponents control.
pub fn card() -> CardDefinition {
    let warriors = || ObjectFilter::permanent().you_control().subtype("Warrior");
    CardDefinition::creature(
        GORNOG_THE_RED_REAPER,
        "Gornog, the Red Reaper",
        "{2}{R}",
        &["Minotaur", "Warrior"],
        2,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Haste])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::creature().subtype("Coward"),
        restriction: Restriction::CantBlockCreatures(ObjectFilter::permanent().subtype("Warrior")),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::new(EventKind::Attacked)
                    .object(warriors().attacking_player(ControllerFilter::Any)),
            ),
            vec![
                // Two-player exactness: the player attacked is the opponent.
                TargetSpec::object(opponents_creature()),
            ],
            // Rule 205.1a: its creature types are replaced, with no duration (611.2a).
            Effect::Continuous {
                what: Objects::Target(0),
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    set_subtypes: Some(vec!["Coward".to_string()]),
                    ..Default::default()
                }),
                until_end_of_turn: false,
            },
        )
        .with_text("Whenever one or more Warriors you control attack a player, target creature that player controls becomes a Coward."),
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: warriors().attacking(),
        power: count(
            ObjectFilter::permanent()
                .subtype("Coward")
                .opponent_controls(),
        ),
        toughness: Amount::Fixed(0),
    }))
}

use crate::helpers::*;
use crate::ids::ROOTWISE_SURVIVOR;
use mtg_engine_core::ability::Keyword::Haste;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rootwise Survivor: Haste
// Survival — At the beginning of your second main phase, if this creature is tapped, put three +1/+1 counters on up to one target land you control. That land becomes a 0/0 Elemental creature in addition to its other types. It gains haste until your next turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROOTWISE_SURVIVOR,
        "Rootwise Survivor",
        "{3}{G}{G}",
        &["Human", "Survivor"],
        3,
        4,
    )
    .with_keywords(&[Haste])
    .with_ability(survival(
        vec![TargetSpec::object(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
        )
        .optional()],
        Effect::seq(vec![
            plus_one(Objects::Target(0), 3),
            Effect::Continuous {
                what: Objects::Target(0),
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_types: vec![CardType::Creature],
                    add_subtypes: vec!["Elemental".into()],
                    set_base_pt: Some((0, 0)),
                    ..Default::default()
                }),
                until_end_of_turn: false,
            },
            Effect::UntilYourNextTurn(Box::new(Effect::gain_keyword(Objects::Target(0), Haste))),
        ]),
        "Survival — At the beginning of your second main phase, if this creature is tapped, put three +1/+1 counters on up to one target land you control. That land becomes a 0/0 Elemental creature in addition to its other types. It gains haste until your next turn.",
    ))
}

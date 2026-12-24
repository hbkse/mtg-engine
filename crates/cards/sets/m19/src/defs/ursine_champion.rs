use crate::helpers::*;
use crate::ids::URSINE_CHAMPION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;

// Ursine Champion: {5}{G}: This creature gets +3/+3 and becomes a Bear Berserker until end of turn. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        URSINE_CHAMPION,
        "Ursine Champion",
        "{1}{G}",
        &["Human", "Berserker"],
        2,
        2,
    )
    .with_ability(
        Ability::activated_once_per_turn(
            vec![mana("{5}{G}")],
            vec![],
            Effect::seq(vec![
                Effect::pump_self(3, 3),
                // Rule 205.1a: "becomes a Bear Berserker" replaces its
                // creature types.
                Effect::until_end_of_turn(
                    Objects::This,
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        set_subtypes: Some(vec!["Bear".into(), "Berserker".into()]),
                        ..Default::default()
                    }),
                ),
            ]),
        )
        .with_text("{5}{G}: This creature gets +3/+3 and becomes a Bear Berserker until end of turn. Activate only once each turn."),
    )
}

use crate::ids::OMNIBIAN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Omnibian: {T}: Target creature becomes a Frog with base power and toughness 3/3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(OMNIBIAN, "Omnibian", "{1}{G}{G}{U}", &["Frog"], 3, 3).with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::until_end_of_turn(
                Objects::Target(0),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    // Rule 205.1a: replaces its creature types.
                    set_subtypes: Some(vec!["Frog".into()]),
                    set_base_pt: Some((3, 3)),
                    ..Default::default()
                }),
            ),
        )
        .with_text("{T}: Target creature becomes a Frog with base power and toughness 3/3 until end of turn."),
    )
}

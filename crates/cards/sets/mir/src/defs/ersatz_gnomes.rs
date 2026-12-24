use crate::ids::ERSATZ_GNOMES;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Ersatz Gnomes: {T}: Target spell becomes colorless.
// {T}: Target permanent becomes colorless until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ERSATZ_GNOMES, "Ersatz Gnomes", "{3}", &["Gnome"], 1, 1)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::spell()],
                Effect::Continuous {
                    what: Objects::Target(0),
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        set_colors: Some(vec![]),
                        ..Default::default()
                    }),
                    until_end_of_turn: false,
                },
            )
            .with_text("{T}: Target spell becomes colorless."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::permanent()],
                Effect::until_end_of_turn(
                    Objects::Target(0),
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        set_colors: Some(vec![]),
                        ..Default::default()
                    }),
                ),
            )
            .with_text("{T}: Target permanent becomes colorless until end of turn."),
        )
}

use crate::helpers::*;
use crate::ids::VODALIAN_MYSTIC;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Vodalian Mystic: {T}: Target instant or sorcery spell becomes the color of your choice.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VODALIAN_MYSTIC,
        "Vodalian Mystic",
        "{1}{U}",
        &["Merfolk", "Wizard"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(instant_or_sorcery_spell())],
            Effect::seq(vec![
                Effect::ChooseColor,
                // Rule 611.2a: no duration, so it lasts.
                Effect::Continuous {
                    what: Objects::Target(0),
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        set_chosen_color: true,
                        ..Default::default()
                    }),
                    until_end_of_turn: false,
                },
            ]),
        )
        .with_text("{T}: Target instant or sorcery spell becomes the color of your choice."),
    )
}

use crate::ids::TIDAL_VISIONARY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Tidal Visionary: {T}: Target creature becomes the color of your choice until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TIDAL_VISIONARY,
        "Tidal Visionary",
        "{U}",
        &["Merfolk", "Wizard"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::ChooseColor,
                // Rules 608.2d / 611.2c: the color chosen is fixed into the effect.
                Effect::Continuous {
                    what: Objects::Target(0),
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        set_chosen_color: true,
                        ..Default::default()
                    }),
                    until_end_of_turn: true,
                },
            ]),
        )
        .with_text("{T}: Target creature becomes the color of your choice until end of turn."),
    )
}

use crate::ids::IMAGECRAFTER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Imagecrafter: {T}: Choose a creature type other than Wall. Target creature becomes that type until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IMAGECRAFTER,
        "Imagecrafter",
        "{U}",
        &["Human", "Wizard"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::choose_creature_type_other_than(&["Wall"]),
                // Rule 205.1a: it replaces its creature types.
                Effect::until_end_of_turn(
                    Objects::Target(0),
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        set_chosen_type: true,
                        ..Default::default()
                    }),
                ),
            ]),
        )
        .with_text("{T}: Choose a creature type other than Wall. Target creature becomes that type until end of turn."),
    )
}

use crate::helpers::*;
use crate::ids::ALCHORS_TOMB;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Alchor's Tomb: {2}, {T}: Target permanent you control becomes the color of your choice.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ALCHORS_TOMB, "Alchor's Tomb", "{4}").with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap],
            vec![TargetSpec::permanent().you_control()],
            Effect::seq(vec![
                Effect::ChooseColor,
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
        .with_text("{2}, {T}: Target permanent you control becomes the color of your choice."),
    )
}

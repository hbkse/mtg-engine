use crate::helpers::*;
use crate::ids::RAINBOW_CROW;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;

// Rainbow Crow: Flying
// {1}: This creature becomes the color of your choice until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RAINBOW_CROW, "Rainbow Crow", "{3}{U}", &["Bird"], 2, 2)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::activated(
                vec![mana("{1}")],
                vec![],
                Effect::seq(vec![
                    Effect::ChooseColor,
                    // Rules 608.2d / 611.2c: the color chosen is fixed into the
                    // effect as it's created.
                    Effect::Continuous {
                        what: Objects::This,
                        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            set_chosen_color: true,
                            ..Default::default()
                        }),
                        until_end_of_turn: true,
                    },
                ]),
            )
            .with_text("{1}: This creature becomes the color of your choice until end of turn."),
        )
}

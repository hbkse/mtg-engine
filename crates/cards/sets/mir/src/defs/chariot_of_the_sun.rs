use crate::helpers::*;
use crate::ids::CHARIOT_OF_THE_SUN;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Chariot of the Sun: {2}, {T}: Until end of turn, target creature you control gains flying and has base toughness 1.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CHARIOT_OF_THE_SUN, "Chariot of the Sun", "{3}").with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap],
            vec![TargetSpec::creature().you_control()],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
                Effect::until_end_of_turn(
                    Objects::Target(0),
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        set_base_toughness: Some(1),
                        ..Default::default()
                    }),
                ),
            ]),
        )
        .with_text("{2}, {T}: Until end of turn, target creature you control gains flying and has base toughness 1."),
    )
}

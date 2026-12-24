use crate::helpers::*;
use crate::ids::ANCIENT_KAVU;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;

// Ancient Kavu: {2}: This creature becomes colorless until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ANCIENT_KAVU, "Ancient Kavu", "{3}{R}", &["Kavu"], 3, 3).with_ability(
        Ability::activated(
            vec![mana("{2}")],
            vec![],
            Effect::until_end_of_turn(
                Objects::This,
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    set_colors: Some(vec![]),
                    ..Default::default()
                }),
            ),
        )
        .with_text("{2}: This creature becomes colorless until end of turn."),
    )
}

use crate::helpers::*;
use crate::ids::STUFFED_BEAR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;

// Stuffed Bear: {2}: This artifact becomes a 4/4 green Bear artifact creature until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(STUFFED_BEAR, "Stuffed Bear", "{2}").with_ability(
        Ability::activated(
            vec![mana("{2}")],
            vec![],
            Effect::Continuous {
                what: Objects::This,
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_types: vec![CardType::Creature],
                    set_subtypes: Some(vec!["Bear".to_string()]),
                    set_colors: Some(vec![Color::Green]),
                    set_base_pt: Some((4, 4)),
                    ..Default::default()
                }),
                until_end_of_turn: true,
            },
        )
        .with_text(
            "{2}: This artifact becomes a 4/4 green Bear artifact creature until end of turn.",
        ),
    )
}

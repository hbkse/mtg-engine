use crate::helpers::*;
use crate::ids::SCALE_UP;

use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Scale Up: Until end of turn, target creature you control becomes a green Wurm with base power and toughness 6/4.
// Overload {4}{G}{G} (You may cast this spell for its overload cost. If you do, change "target" in its text to "each.")
pub fn card() -> CardDefinition {
    let becomes_wurm = |what| Effect::Continuous {
        what,
        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
            set_colors: Some(vec![Color::Green]),
            set_subtypes: Some(vec!["Wurm".into()]),
            set_base_pt: Some((6, 4)),
            ..Default::default()
        }),
        until_end_of_turn: true,
    };
    CardDefinition::sorcery(SCALE_UP, "Scale Up", "{G}")
        .spell(
            vec![TargetSpec::creature().you_control()],
            becomes_wurm(Objects::Target(0)),
        )
        .with_overload(
            "{4}{G}{G}",
            becomes_wurm(Objects::Matching(creatures_you_control())),
        )
}

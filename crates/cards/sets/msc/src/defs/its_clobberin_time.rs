use crate::helpers::*;
use crate::ids::ITS_CLOBBERIN_TIME;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// It's Clobberin' Time!: Choose one —
// • Target creature you control deals damage equal to its power to target creature an opponent controls.
// • Destroy target artifact or enchantment.
// Rebound
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ITS_CLOBBERIN_TIME, "It's Clobberin' Time!", "{2}{G}")
        .with_keywords(&[Keyword::Rebound])
        .modal(vec![
            (
                vec![
                    TargetSpec::creature().you_control(),
                    TargetSpec::creature().opponent_controls(),
                ],
                deals_its(0, 1, Quantity::Power),
            ),
            (
                vec![TargetSpec::object(artifact_or_enchantment())],
                Effect::Destroy(Objects::Target(0)),
            ),
        ])
}

use crate::ids::RIMEFUR_REINDEER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rimefur Reindeer: Whenever an enchantment you control enters, tap target creature an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RIMEFUR_REINDEER,
        "Rimefur Reindeer",
        "{3}{W}",
        &["Elk"],
        3,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .with_type(CardType::Enchantment)
                    .you_control(),
            ),
            vec![TargetSpec::object(
                ObjectFilter::creature().opponent_controls(),
            )],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text(
            "Whenever an enchantment you control enters, tap target creature an opponent controls.",
        ),
    )
}

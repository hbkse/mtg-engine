use crate::helpers::*;
use crate::ids::TIMESTREAM_NAVIGATOR;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, PlayerRef};

// Timestream Navigator: Ascend (If you control ten or more permanents, you get the city's blessing for the rest of the game.)
// {2}{U}{U}, {T}, Put this creature on the bottom of its owner's library: Take an extra turn after this one. Activate only if you have the city's blessing.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TIMESTREAM_NAVIGATOR,
        "Timestream Navigator",
        "{1}{U}",
        &["Human", "Pirate", "Wizard"],
        1,
        1,
    )
    .with_ability(Ability::ascend())
    .with_ability(
        Ability::Activated(ActivatedAbility {
            condition: Some(Condition::citys_blessing()),
            ..ActivatedAbility::new(
                vec![mana("{2}{U}{U}"), Cost::Tap, Cost::PutThisOnBottomOfLibrary],
                vec![],
                Effect::ExtraTurn {
                    player: PlayerRef::Controller,
                    rules: vec![],
                },
            )
        })
        .with_text("{2}{U}{U}, {T}, Put this creature on the bottom of its owner's library: Take an extra turn after this one. Activate only if you have the city's blessing."),
    )
}

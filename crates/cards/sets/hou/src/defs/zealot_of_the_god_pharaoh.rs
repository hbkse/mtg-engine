use crate::helpers::*;
use crate::ids::ZEALOT_OF_THE_GOD_PHARAOH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Zealot of the God-Pharaoh: {4}{R}: This creature deals 2 damage to target opponent or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZEALOT_OF_THE_GOD_PHARAOH,
        "Zealot of the God-Pharaoh",
        "{3}{R}",
        &["Minotaur", "Archer"],
        4,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{4}{R}")],
            vec![TargetSpec::with_filter(TargetFilter::AnyOf(vec![
                TargetFilter::Player(ControllerFilter::Opponent),
                TargetFilter::Object(planeswalker()),
            ]))],
            Effect::damage(2, 0),
        )
        .with_text("{4}{R}: This creature deals 2 damage to target opponent or planeswalker."),
    )
}

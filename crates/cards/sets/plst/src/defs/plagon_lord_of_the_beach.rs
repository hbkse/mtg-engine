use crate::helpers::*;
use crate::ids::PLAGON_LORD_OF_THE_BEACH;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Plagon, Lord of the Beach: When Plagon enters, draw a card for each creature you control with toughness greater than its power.
// {W/U}: Target creature you control assigns combat damage equal to its toughness rather than its power this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PLAGON_LORD_OF_THE_BEACH,
        "Plagon, Lord of the Beach",
        "{2}{U}",
        &["Starfish", "Wizard"],
        0,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: count(creatures_you_control().toughness_above_power()),
            },
        )
        .with_text("When Plagon enters, draw a card for each creature you control with toughness greater than its power."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{W/U}")],
            vec![TargetSpec::object(creatures_you_control())],
            Effect::rule_about(Objects::Target(0), |filter| {
                StaticAbility::AssignCombatDamageByToughness { filter }
            }),
        )
        .with_text("{W/U}: Target creature you control assigns combat damage equal to its toughness rather than its power this turn."),
    )
}

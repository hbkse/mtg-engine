use crate::helpers::*;
use crate::ids::IMMOBILIZER_ELDRAZI;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Immobilizer Eldrazi: Devoid (This card has no color.)
// {2}{C}: Each creature with toughness greater than its power can't block this turn. ({C} represents colorless mana.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(IMMOBILIZER_ELDRAZI, "Immobilizer Eldrazi", "{1}{R}", &["Eldrazi", "Drone"], 2, 1)
        .devoid()
        .with_ability(
            // Rule 611.2c: a rules change, so it covers creatures that arrive
            // (or change size) later this turn.
            Ability::activated(
                vec![mana("{2}{C}")],
                vec![],
                Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Restriction {
                    filter: ObjectFilter::creature().toughness_above_power(),
                    restriction: Restriction::CantBlock,
                })]),
            )
            .with_text("{2}{C}: Each creature with toughness greater than its power can't block this turn. ({C} represents colorless mana.)"),
        )
}

use crate::helpers::*;
use crate::ids::FLAMECACHE_GECKO;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;

// Flamecache Gecko: When this creature enters, if an opponent lost life this turn, add {B}{R}.
// {1}{R}, Discard a card: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLAMECACHE_GECKO,
        "Flamecache Gecko",
        "{1}{R}",
        &["Lizard", "Warlock"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::opponent_lost_life_this_turn(),
            vec![],
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Black, ManaType::Red])),
        )
        .with_text("When this creature enters, if an opponent lost life this turn, add {B}{R}."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{R}"), mtg_engine_core::ability::Cost::DiscardCard],
            vec![],
            Effect::draw(1),
        )
        .with_text("{1}{R}, Discard a card: Draw a card."),
    )
}

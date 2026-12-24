use crate::helpers::*;
use crate::ids::FAMISHED_FORAGERS;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;

// Famished Foragers: When this creature enters, if an opponent lost life this turn, add {R}{R}{R}.
// {2}{R}, Discard a card: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FAMISHED_FORAGERS,
        "Famished Foragers",
        "{3}{R}",
        &["Vampire"],
        4,
        3,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::opponent_lost_life_this_turn(),
            vec![],
            Effect::produce(ManaProduce::Fixed(vec![
                ManaType::Red,
                ManaType::Red,
                ManaType::Red,
            ])),
        )
        .with_text("When this creature enters, if an opponent lost life this turn, add {R}{R}{R}."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{R}"), Cost::DiscardCard],
            vec![],
            Effect::draw(1),
        )
        .with_text("{2}{R}, Discard a card: Draw a card."),
    )
}

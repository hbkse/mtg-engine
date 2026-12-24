use crate::helpers::*;
use crate::ids::ARBITER_OF_WOE;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Arbiter of Woe: As an additional cost to cast this spell, sacrifice a creature. Flying. When this creature enters, each opponent discards a card and loses 2 life. You draw a card and gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARBITER_OF_WOE,
        "Arbiter of Woe",
        "{4}{B}{B}",
        &["Demon"],
        5,
        4,
    )
    .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
        creatures_you_control(),
    )))
    .with_keywords(&[Flying])
    .with_ability(Ability::when_enters(Effect::seq(vec![
        discard_for(1, PlayerRef::EachOpponent),
        lose(2, PlayerRef::EachOpponent),
        Effect::draw(1),
        Effect::gain_life(2),
    ])).with_text("When this creature enters, each opponent discards a card and loses 2 life. You draw a card and gain 2 life."))
}

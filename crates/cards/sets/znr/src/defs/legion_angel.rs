use crate::ids::LEGION_ANGEL;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Legion Angel: Flying
// When this creature enters, you may reveal a card you own named Legion Angel from outside the game and put it into your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LEGION_ANGEL,
        "Legion Angel",
        "{2}{W}{W}",
        &["Angel", "Warrior"],
        4,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(
        // Rule 400.11b: a card from outside the game.
        Ability::when_enters(Effect::from_outside_game_to_hand(
            ObjectFilter::in_zone(FilterZone::Any).named("Legion Angel"),
        ))
        .with_text("When this creature enters, you may reveal a card you own named Legion Angel from outside the game and put it into your hand."),
    )
}

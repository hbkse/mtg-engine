use crate::ids::NORTH_WIND_AVATAR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// North Wind Avatar: Flying
// When this creature enters, if you cast it, you may put a card you own from outside the game into your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NORTH_WIND_AVATAR,
        "North Wind Avatar",
        "{2}{U}{U}{R}",
        &["Dragon", "Spirit", "Avatar"],
        5,
        5,
    )
    .with_ability(Ability::Keyword(Keyword::Flying))
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::YouCastIt,
            vec![],
            // Rule 400.11b: a card from outside the game.
            Effect::from_outside_game_to_hand(ObjectFilter::in_zone(FilterZone::Any)),
        )
        .with_text("When this creature enters, if you cast it, you may put a card you own from outside the game into your hand."),
    )
}

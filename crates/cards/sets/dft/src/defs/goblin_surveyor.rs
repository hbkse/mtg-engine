use crate::helpers::*;
use crate::ids::GOBLIN_SURVEYOR;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Goblin Surveyor: Trample
// Start your engines! (If you have no speed, it starts at 1. It increases once on each of your turns when an opponent loses life. Max speed is 4.)
// Max speed — {3}, Exile this card from your graveyard: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_SURVEYOR,
        "Goblin Surveyor",
        "{2}{R}",
        &["Goblin", "Scout"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::start_your_engines())
    .with_ability(Ability::max_speed(graveyard_ability(
        vec![mana("{3}"), Cost::ExileThis],
        Effect::draw(1),
        None,
        "Max speed — {3}, Exile this card from your graveyard: Draw a card.",
    )))
}

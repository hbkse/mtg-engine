use crate::helpers::*;
use crate::ids::OATH_OF_JACE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Oath of Jace: When Oath of Jace enters, draw three cards, then discard two cards.
// At the beginning of your upkeep, scry X, where X is the number of planeswalkers you control.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(OATH_OF_JACE, "Oath of Jace", "{2}{U}")
        .legendary()
        .with_ability(
            Ability::when_enters(Effect::seq(vec![Effect::draw(3), discard(2)]))
                .with_text("When Oath of Jace enters, draw three cards, then discard two cards."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::scry(count(planeswalkers_you_control())),
            )
            .with_text("At the beginning of your upkeep, scry X, where X is the number of planeswalkers you control."),
        )
}

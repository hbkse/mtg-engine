use crate::helpers::*;
use crate::ids::SHROUDSTOMPER;
use mtg_engine_core::ability::{Ability, Keyword::Deathtouch, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Shroudstomper: Deathtouch
// Whenever this creature enters or attacks, each opponent loses 2 life. You gain 2 life and draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHROUDSTOMPER,
        "Shroudstomper",
        "{3}{W}{W}{B}{B}",
        &["Elemental"],
        5,
        5,
    )
    .with_keywords(&[Deathtouch])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![],
            Effect::seq(vec![drain(2), Effect::draw(1)]),
        )
        .with_text("Whenever this creature enters or attacks, each opponent loses 2 life. You gain 2 life and draw a card."),
    )
}

use crate::ids::VEGA_THE_WATCHER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Vega, the Watcher: Flying
// Whenever you cast a spell from anywhere other than your hand, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VEGA_THE_WATCHER,
        "Vega, the Watcher",
        "{1}{W}{U}",
        &["Bird", "Spirit"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().not_cast_from_hand()),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever you cast a spell from anywhere other than your hand, draw a card."),
    )
}

use crate::ids::GREAT_FIERCE_BEE;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Great Fierce Bee: Flying
// Whenever one or more other creatures die, scry 1. (Look at the top card of your library. You may put that card on the bottom.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GREAT_FIERCE_BEE,
        "Great Fierce Bee",
        "{2}{B}",
        &["Insect"],
        2,
        2,
    )
    .with_keywords(&[Flying])
    // Rule 603.2c: once for creatures that die at the same time.
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(EventFilter::dies(ObjectFilter::creature().other())),
            vec![],
            Effect::scry(1),
        )
        .with_text("Whenever one or more other creatures die, scry 1."),
    )
}

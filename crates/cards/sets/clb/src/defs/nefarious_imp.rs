use crate::ids::NEFARIOUS_IMP;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Nefarious Imp: Flying
// Whenever one or more permanents you control leave the battlefield, scry 1. (Look at the top card of your library. You may put that card on the bottom.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(NEFARIOUS_IMP, "Nefarious Imp", "{2}{B}", &["Imp"], 2, 1)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                // Rules 603.2c / 603.10a: this creature leaving counts.
                Trigger::OneOrMore(EventFilter::leaves_battlefield(
                    ObjectFilter::permanent().you_control(),
                )),
                vec![],
                Effect::scry(1),
            )
            .with_text(
                "Whenever one or more permanents you control leave the battlefield, scry 1.",
            ),
        )
}

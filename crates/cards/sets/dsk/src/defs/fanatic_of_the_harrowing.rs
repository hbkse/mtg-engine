use crate::helpers::discard_for;
use crate::ids::FANATIC_OF_THE_HARROWING;
use mtg_engine_core::ability::{Ability, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, Window};

// Fanatic of the Harrowing: When this creature enters, each player discards a card. If you discarded a card this way, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FANATIC_OF_THE_HARROWING,
        "Fanatic of the Harrowing",
        "{3}{B}",
        &["Human", "Cleric"],
        2,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            discard_for(1, PlayerRef::EachPlayer),
            // Rule 608.2c: "this way" judges only this resolution's discards.
            Effect::when(
                Condition::Happened {
                    event: EventFilter::discarded(Who::You),
                    window: Window::ThisResolution,
                },
                Effect::draw(1),
            ),
        ]))
        .with_text("When this creature enters, each player discards a card. If you discarded a card this way, draw a card."),
    )
}

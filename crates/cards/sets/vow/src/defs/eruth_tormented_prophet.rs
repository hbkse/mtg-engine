use crate::helpers::*;
use crate::ids::ERUTH_TORMENTED_PROPHET;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayUntil;

// Eruth, Tormented Prophet: If you would draw a card, exile the top two cards of your library instead. You may play those cards this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ERUTH_TORMENTED_PROPHET,
        "Eruth, Tormented Prophet",
        "{1}{U}{R}",
        &["Human", "Wizard"],
        2,
        4,
    )
    .legendary()
    // Rule 614.1a.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::Draw {
            who: Who::You,
            condition: None,
            already_drawn: 0,
        },
        instead: Instead::Effect(Box::new(may_play_top(2, None, PlayUntil::EndOfTurn))),
    }))
}

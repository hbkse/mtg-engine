use crate::helpers::*;
use crate::ids::PROSPER_TOME_BOUND;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayUntil};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Prosper, Tome-Bound: Deathtouch
// Mystic Arcanum — At the beginning of your end step, exile the top card of your library. Until the end of your next turn, you may play that card.
// Pact Boon — Whenever you play a card from exile, create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PROSPER_TOME_BOUND,
        "Prosper, Tome-Bound",
        "{2}{B}{R}",
        &["Tiefling", "Warlock"],
        1,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            may_play_top(1, None, PlayUntil::EndOfYourNextTurn),
        )
        .with_text("Mystic Arcanum — At the beginning of your end step, exile the top card of your library. Until the end of your next turn, you may play that card."),
    )
    .with_ability(
        Ability::triggered(
            // Rules 701.18b / 108.2: to play a card is to play it as a land or cast
            // it as a spell; a cast copy of a card isn't one.
            Trigger::AnyOf(vec![
                Trigger::On(
                    EventFilter::new(EventKind::LandPlayed)
                        .by(Who::You)
                        .from(FilterZone::Exile),
                ),
                Trigger::casts(
                    Who::You,
                    ObjectFilter::spell()
                        .represented_by_card()
                        .cast_from(FilterZone::Exile),
                ),
            ]),
            vec![],
            Effect::create_tokens(token("afr", token_ids::TREASURE), 1),
        )
        .with_text("Pact Boon — Whenever you play a card from exile, create a Treasure token."),
    )
}

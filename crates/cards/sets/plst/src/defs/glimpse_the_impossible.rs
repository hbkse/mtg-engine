use crate::helpers::*;
use crate::ids::GLIMPSE_THE_IMPOSSIBLE;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayUntil, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Glimpse the Impossible: Exile the top three cards of your library. You may play those cards this turn. At the beginning of the next end step, if any of those cards remain exiled, put them into your graveyard, then create a 0/1 colorless Eldrazi Spawn creature token for each card put into your graveyard this way. Those tokens have "Sacrifice this token: Add {C}."
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GLIMPSE_THE_IMPOSSIBLE, "Glimpse the Impossible", "{2}{R}").spell(
        vec![],
        Effect::seq(vec![
            may_play_top(3, None, PlayUntil::EndOfTurn),
            // Rule 603.7c: the cards are fixed now; only those still exiled
            // are put into the graveyard.
            at_next_end_step(Effect::seq(vec![
                Effect::PutIntoGraveyard(Objects::Matching(
                    ObjectFilter::card_in_exile().among(Objects::named("exiled")),
                )),
                // "This way": those that reached the graveyard (614.6).
                Effect::create_tokens_for(
                    PlayerRef::Controller,
                    token("mh3", token_ids::ELDRAZI_SPAWN),
                    Amount::CountEvents {
                        event: EventFilter::new(EventKind::ZoneChange).to(FilterZone::Graveyard),
                        window: Window::ThisResolution,
                    },
                ),
            ])),
        ]),
    )
}

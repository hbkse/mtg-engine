use crate::helpers::*;
use crate::ids::MONUMENT_TO_ENDURANCE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::event::EventFilter;

// Monument to Endurance: Whenever you discard a card, choose one that hasn't been chosen this turn —
// • Draw a card.
// • Create a Treasure token.
// • Each opponent loses 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MONUMENT_TO_ENDURANCE, "Monument to Endurance", "{3}").with_ability(
        Ability::triggered_modal(
            Trigger::On(EventFilter::discarded(Who::You)),
            None,
            vec![
                (vec![], Effect::draw(1)),
                (
                    vec![],
                    Effect::create_tokens(token("dft", token_ids::TREASURE), 1),
                ),
                (vec![], lose(3, PlayerRef::EachOpponent)),
            ],
            false,
        )
        .modes_once_each_turn()
        .with_text("Whenever you discard a card, choose one that hasn't been chosen this turn —"),
    )
}

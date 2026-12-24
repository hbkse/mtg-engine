use crate::helpers::*;
use crate::ids::THE_COUNCIL_OF_FOUR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventPredicate};
use mtg_engine_core::target::ObjectFilter;

// The Council of Four: Whenever a player draws their second card during their turn, you draw a card.
// Whenever a player casts their second spell during their turn, you create a 2/2 white Knight creature token.
pub fn card() -> CardDefinition {
    // Rule 603.2: "during their turn" is part of the trigger event.
    let during_their_turn = |event: EventFilter| {
        Trigger::On(
            event
                .with(EventPredicate::PlayerIs(PlayerRef::ActivePlayer))
                .nth(2),
        )
    };
    CardDefinition::creature(THE_COUNCIL_OF_FOUR, "The Council of Four", "{3}{W}{U}", &["Human", "Noble"], 0, 8)
        .legendary()
        .with_ability(
            Ability::triggered(
                during_their_turn(EventFilter::drew(Who::Any)),
                vec![],
                Effect::draw(1),
            )
            .with_text("Whenever a player draws their second card during their turn, you draw a card."),
        )
        .with_ability(
            Ability::triggered(
                during_their_turn(EventFilter::cast(Who::Any, ObjectFilter::spell())),
                vec![],
                Effect::create_tokens(token("clb", token_ids::KNIGHT_2_2_WHITE), 1),
            )
            .with_text("Whenever a player casts their second spell during their turn, you create a 2/2 white Knight creature token."),
        )
}

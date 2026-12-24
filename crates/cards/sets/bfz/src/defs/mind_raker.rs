use crate::helpers::*;
use crate::ids::MIND_RAKER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Mind Raker: Devoid (This card has no color.)
// When this creature enters, you may put a card an opponent owns from exile into that player's graveyard. If you do, each opponent discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MIND_RAKER, "Mind Raker", "{3}{B}", &["Eldrazi", "Processor"], 3, 3)
        .devoid()
        // Rules 118.12 / 118.3: "you may put ... If you do".
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::if_you_put_into_graveyard(opponent_card_in_exile(), 1, discard_for(1, PlayerRef::EachOpponent)),
            )
            .with_text("When this creature enters, you may put a card an opponent owns from exile into that player's graveyard. If you do, each opponent discards a card."),
        )
}

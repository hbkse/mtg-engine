use crate::helpers::*;
use crate::ids::GREEN_GOBLIN_REVENANT;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, Window};

// Green Goblin, Revenant: Flying, deathtouch
// Whenever Green Goblin attacks, discard a card. Then draw a card for each card you've discarded this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GREEN_GOBLIN_REVENANT,
        "Green Goblin, Revenant",
        "{3}{B}{R}",
        &["Goblin", "Human", "Villain"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Flying, Deathtouch])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::seq(vec![
                discard(1),
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::CountEvents {
                        event: EventFilter::discarded(Who::You),
                        window: Window::ThisTurn,
                    },
                },
            ]),
        )
        .with_text("Whenever Green Goblin attacks, discard a card. Then draw a card for each card you've discarded this turn."),
    )
}

use crate::helpers::*;
use crate::ids::KATARA_WATERBENDING_MASTER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::target::ObjectFilter;

// Katara, Waterbending Master: Whenever you cast a spell during an opponent's turn, you get an experience counter.
// Whenever Katara attacks, you may draw a card for each experience counter you have. If you do, discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KATARA_WATERBENDING_MASTER,
        "Katara, Waterbending Master",
        "{1}{U}",
        &["Human", "Warrior", "Ally"],
        1,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::While {
                trigger: Box::new(Trigger::you_cast(ObjectFilter::spell())),
                condition: Condition::Not(Box::new(Condition::YourTurn)),
            },
            vec![],
            Effect::experience(PlayerRef::Controller, 1),
        )
        .with_text("Whenever you cast a spell during an opponent's turn, you get an experience counter."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::DrawCards {
                        player: PlayerRef::Controller,
                        count: Amount::experience(PlayerRef::Controller),
                    },
                    Effect::when(
                        Condition::Happened {
                            event: EventFilter::drew(Who::You),
                            window: Window::ThisResolution,
                        },
                        discard(1),
                    ),
                ])),
            },
        )
        .with_text("Whenever Katara attacks, you may draw a card for each experience counter you have. If you do, discard a card."),
    )
}

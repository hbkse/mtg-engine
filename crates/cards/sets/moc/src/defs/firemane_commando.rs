use crate::ids::FIREMANE_COMMANDO;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventPredicate, Window};

// Firemane Commando: Flying
// Whenever you attack with two or more creatures, draw a card.
// Whenever another player attacks with two or more creatures, they draw a card if none of those creatures attacked you.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FIREMANE_COMMANDO,
        "Firemane Commando",
        "{3}{W}",
        &["Angel", "Soldier"],
        4,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(Trigger::attack(Who::You, 2), vec![], Effect::draw(1))
            .with_text("Whenever you attack with two or more creatures, draw a card."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::attack(Who::Opponent, 2),
            vec![],
            Effect::when(
                // Rule 508.1b: "you", not a planeswalker or a battle; the
                // attack as it was declared, once a combat.
                Condition::Not(Box::new(Condition::Happened {
                    event: EventFilter::attacked(Who::Opponent)
                        .with(EventPredicate::ObjectAttackedPlayer(PlayerRef::Controller)),
                    window: Window::ThisCombat,
                })),
                // Rule 508.1: only the active player attacks.
                Effect::DrawCards {
                    player: PlayerRef::ActivePlayer,
                    count: Amount::Fixed(1),
                },
            ),
        )
        .with_text("Whenever another player attacks with two or more creatures, they draw a card if none of those creatures attacked you."),
    )
}

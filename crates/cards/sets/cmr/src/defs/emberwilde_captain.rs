use crate::helpers::*;
use crate::ids::EMBERWILDE_CAPTAIN;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Emberwilde Captain: When this creature enters, you become the monarch.
// Whenever an opponent attacks you while you're the monarch, this creature deals damage to that player equal to the number of cards in their hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EMBERWILDE_CAPTAIN,
        "Emberwilde Captain",
        "{3}{R}",
        &["Djinn", "Pirate"],
        4,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::become_monarch(PlayerRef::Controller))
            .with_text("When this creature enters, you become the monarch."),
    )
    .with_ability(
        Ability::triggered(
            // Rule 603.2: being the monarch is part of the event, not asked again
            // as the ability resolves.
            Trigger::While {
                trigger: Box::new(Trigger::AttacksPlayer {
                    attacker: Who::Opponent,
                    defender: Who::You,
                }),
                condition: Condition::you_are_the_monarch(),
            },
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                // Rule 508.1: only the active player attacks.
                to: DamageTo::Players(PlayerRef::ActivePlayer),
                amount: count(
                    ObjectFilter::card_in_hand().owned_by(ControllerFilter::ActivePlayer),
                ),
            },
        )
        .with_text("Whenever an opponent attacks you while you're the monarch, this creature deals damage to that player equal to the number of cards in their hand."),
    )
}

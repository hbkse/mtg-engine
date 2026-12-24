use crate::helpers::*;
use crate::ids::TOLLS_OF_WAR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;

// Tolls of War: When this enchantment enters, create a Clue token. (It's an artifact with "{2}, Sacrifice this token: Draw a card.")
// Whenever you sacrifice a permanent during your turn, create a 1/1 white Ally creature token. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(TOLLS_OF_WAR, "Tolls of War", "{W}{B}")
        .with_ability(
            Ability::when_enters(create_clue())
                .with_text("When this enchantment enters, create a Clue token."),
        )
        .with_ability(
            // Rule 603.2h: it triggers only once each turn.
            Ability::triggered_once_per_turn(
                Trigger::While {
                    trigger: Box::new(Trigger::sacrificed(ObjectFilter::permanent().you_control())),
                    condition: Condition::YourTurn,
                },
                vec![],
                create_ally(1),
            )
            .with_text("Whenever you sacrifice a permanent during your turn, create a 1/1 white Ally creature token. This ability triggers only once each turn."),
        )
}

use crate::helpers::*;
use crate::ids::WITHIN_RANGE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Within Range: When this enchantment enters, create two 1/1 red Warrior creature tokens.
// Whenever you attack, each opponent loses life equal to the number of creatures attacking them.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(WITHIN_RANGE, "Within Range", "{3}{B}")
        .with_ability(
            Ability::when_enters(Effect::create_tokens(
                token("tdm", token_ids::WARRIOR_1_1_RED),
                2,
            ))
            .with_text("When this enchantment enters, create two 1/1 red Warrior creature tokens."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::attack(Who::You, 1),
                vec![],
                // Attacking them, not a planeswalker they control.
                Effect::LoseLife {
                    player: PlayerRef::EachOpponent,
                    amount: count(ObjectFilter::creature().attacking_player(ControllerFilter::Opponent)),
                },
            )
            .with_text("Whenever you attack, each opponent loses life equal to the number of creatures attacking them."),
        )
}

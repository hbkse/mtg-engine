use crate::helpers::*;
use crate::ids::KNIGHTS_OF_THE_BLACK_ROSE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, PlayerRef};

// Knights of the Black Rose: When this creature enters, you become the monarch.
// Whenever an opponent becomes the monarch, if you were the monarch as the turn began, that player loses 2 life and you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KNIGHTS_OF_THE_BLACK_ROSE,
        "Knights of the Black Rose",
        "{3}{W}{B}",
        &["Human", "Knight"],
        4,
        4,
    )
    .with_ability(
        Ability::when_enters(Effect::become_monarch(PlayerRef::Controller)).with_text("When this creature enters, you become the monarch."),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::becomes_monarch(Who::Opponent),
            Condition::was_the_monarch_as_turn_began(PlayerRef::Controller),
            vec![],
            Effect::seq(vec![lose(2, PlayerRef::Triggering), Effect::gain_life(2)]),
        )
        .with_text("Whenever an opponent becomes the monarch, if you were the monarch as the turn began, that player loses 2 life and you gain 2 life."),
    )
}

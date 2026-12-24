use crate::helpers::*;
use crate::ids::FORBIDDING_SPIRIT;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Forbidding Spirit: When this creature enters, until your next turn, creatures can't attack you or planeswalkers you control unless their controller pays {2} for each of those creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FORBIDDING_SPIRIT,
        "Forbidding Spirit",
        "{1}{W}{W}",
        &["Spirit", "Cleric"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            // Rules 113.1b / 611.2a: the controller has the cost to attack
            // them until their next turn.
            Effect::UntilYourNextTurn(Box::new(Effect::player_gets(
                PlayerRef::Controller,
                StaticAbility::cost_to_attack(ObjectFilter::creature(), Who::You, cost("{2}"))
                    .or_planeswalkers(),
            ))),
        )
        .with_text("When this creature enters, until your next turn, creatures can't attack you or planeswalkers you control unless their controller pays {2} for each of those creatures."),
    )
}

use crate::helpers::*;
use crate::ids::CLOWN_CAR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::event::EventPredicate;
use mtg_engine_core::object::CounterKind;

// Clown Car: When this Vehicle enters, roll X six-sided dice. For each odd result, create a 1/1 white Clown Robot artifact creature token. For each even result, put a +1/+1 counter on this Vehicle.
// Crew 2
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CLOWN_CAR, "Clown Car", "{X}")
        .with_subtypes(&["Vehicle"])
        .with_pt(1, 1)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::seq(vec![
                    // Rule 107.3m: X of the spell it was.
                    Effect::roll_dice(Amount::X, 6),
                    Effect::create_tokens_for(
                        PlayerRef::Controller,
                        token("unf", token_ids::CLOWN_ROBOT),
                        Amount::dice_rolled(vec![EventPredicate::Not(Box::new(
                            EventPredicate::AmountEven,
                        ))]),
                    ),
                    Effect::PutCounters {
                        on: Objects::This,
                        counter: CounterKind::PlusOnePlusOne,
                        count: Amount::dice_rolled(vec![EventPredicate::AmountEven]),
                    },
                ]),
            )
            .with_text("When this Vehicle enters, roll X six-sided dice. For each odd result, create a 1/1 white Clown Robot artifact creature token. For each even result, put a +1/+1 counter on this Vehicle."),
        )
        .with_ability(Ability::crew(2))
}

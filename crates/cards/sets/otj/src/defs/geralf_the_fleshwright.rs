use crate::helpers::*;
use crate::ids::GERALF_THE_FLESHWRIGHT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Geralf, the Fleshwright: Whenever you cast a spell during your turn other than your first spell that turn, create a 2/2 blue and black Zombie Rogue creature token.
// Whenever a Zombie you control enters, put a +1/+1 counter on it for each other Zombie that entered the battlefield under your control this turn.
pub fn card() -> CardDefinition {
    let zombies_you_control = || ObjectFilter::permanent().subtype("Zombie").you_control();
    CardDefinition::creature(
        GERALF_THE_FLESHWRIGHT,
        "Geralf, the Fleshwright",
        "{2}{U}",
        &["Human", "Warlock"],
        2,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::While {
                trigger: Box::new(Trigger::casts(
                    Who::You,
                    ObjectFilter::spell().nth_or_later_spell_this_turn(2),
                )),
                condition: Condition::YourTurn,
            },
            vec![],
            Effect::create_tokens(token("otj", token_ids::ZOMBIE_ROGUE), 1),
        )
        .with_text("Whenever you cast a spell during your turn other than your first spell that turn, create a 2/2 blue and black Zombie Rogue creature token."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(zombies_you_control()),
            vec![],
            // The count includes it, so "other" is one less.
            Effect::PutCounters {
                on: Objects::Triggering,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Plus(
                    Box::new(Amount::CountEvents {
                        event: EventFilter::enters(zombies_you_control()),
                        window: Window::ThisTurn,
                    }),
                    -1,
                ),
            },
        )
        .with_text("Whenever a Zombie you control enters, put a +1/+1 counter on it for each other Zombie that entered the battlefield under your control this turn."),
    )
}

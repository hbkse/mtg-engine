use crate::helpers::*;
use crate::ids::GOLLUM_RIDDLE_MASTER;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Gollum, Riddle Master: As Gollum enters, choose odd or even. (Zero is even.)
// Whenever an opponent casts a spell with mana value of the chosen quality, choose one that hasn't been chosen —
// • Put a +1/+1 counter on Gollum.
// • Each opponent loses 2 life and you gain 2 life.
// • Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOLLUM_RIDDLE_MASTER,
        "Gollum, Riddle Master",
        "{1}{B}",
        &["Halfling", "Horror"],
        3,
        1,
    )
    .legendary()
    // Rule 607.2f: the choice and the trigger are linked.
    .with_ability(Ability::as_enters_choose(EnterChoiceKind::OddOrEven))
    // Rule 700.2c: "choose one that hasn't been chosen".
    .with_ability(
        Ability::triggered_modal(
            Trigger::casts(Who::Opponent, ObjectFilter::spell().chosen_parity()),
            None,
            vec![
                (vec![], Effect::plus_one_counters_on_self(1)),
                (vec![], drain(2)),
                (vec![], Effect::draw(1)),
            ],
            true,
        )
        .with_text("Whenever an opponent casts a spell with mana value of the chosen quality, choose one that hasn't been chosen —\n• Put a +1/+1 counter on Gollum.\n• Each opponent loses 2 life and you gain 2 life.\n• Draw a card."),
    )
}

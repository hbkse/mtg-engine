use crate::ids::ADDER_STAFF_BOGGART;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Adder-Staff Boggart: When this creature enters, clash with an opponent. If you win, put a +1/+1 counter on this creature. (Each clashing player reveals the top card of their library, then puts that card on their choice of the top or bottom. A player wins if their card had a greater mana value.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ADDER_STAFF_BOGGART,
        "Adder-Staff Boggart",
        "{1}{R}",
        &["Goblin", "Warrior"],
        2,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::clash(),
            Effect::when(Condition::won_clash(), Effect::plus_one_counters_on_self(1)),
        ]))
        .with_text("When this creature enters, clash with an opponent. If you win, put a +1/+1 counter on this creature."),
    )
}

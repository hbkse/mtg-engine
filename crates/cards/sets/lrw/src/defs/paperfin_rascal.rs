use crate::ids::PAPERFIN_RASCAL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Paperfin Rascal: When this creature enters, clash with an opponent. If you win, put a +1/+1 counter on this creature. (Each clashing player reveals the top card of their library, then puts that card on their choice of the top or bottom. A player wins if their card had a greater mana value.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PAPERFIN_RASCAL,
        "Paperfin Rascal",
        "{2}{U}",
        &["Merfolk", "Rogue"],
        2,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::clash(),
            Effect::when(Condition::won_clash(), Effect::plus_one_counters_on_self(1)),
        ]))
        .with_text("When this creature enters, clash with an opponent. If you win, put a +1/+1 counter on this creature."),
    )
}

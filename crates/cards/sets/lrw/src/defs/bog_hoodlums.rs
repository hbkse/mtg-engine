use crate::ids::BOG_HOODLUMS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Bog Hoodlums: This creature can't block.
// When this creature enters, clash with an opponent. If you win, put a +1/+1 counter on this creature. (Each clashing player reveals the top card of their library, then puts that card on their choice of the top or bottom. A player wins if their card had a greater mana value.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BOG_HOODLUMS,
        "Bog Hoodlums",
        "{5}{B}",
        &["Goblin", "Warrior"],
        4,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlock,
    }))
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::clash(),
            Effect::when(Condition::won_clash(), Effect::plus_one_counters_on_self(1)),
        ]))
        .with_text("When this creature enters, clash with an opponent. If you win, put a +1/+1 counter on this creature."),
    )
}

use crate::ids::NATHS_ELITE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Nath's Elite: All creatures able to block this creature do so.
// When this creature enters, clash with an opponent. If you win, put a +1/+1 counter on this creature. (Each clashing player reveals the top card of their library, then puts that card on their choice of the top or bottom. A player wins if their card had a greater mana value.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NATHS_ELITE,
        "Nath's Elite",
        "{4}{G}",
        &["Elf", "Warrior"],
        4,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::AllAbleToBlockDoSo,
    }))
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::clash(),
            Effect::when(Condition::won_clash(), Effect::plus_one_counters_on_self(1)),
        ]))
        .with_text("When this creature enters, clash with an opponent. If you win, put a +1/+1 counter on this creature."),
    )
}

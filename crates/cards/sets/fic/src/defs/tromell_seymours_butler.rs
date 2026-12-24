use crate::helpers::*;
use crate::ids::TROMELL_SEYMOURS_BUTLER;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::object::CounterKind;

// Tromell, Seymour's Butler: Each other nontoken creature you control enters with an additional +1/+1 counter on it.
// {1}, {T}: Proliferate X times, where X is the number of nontoken creatures you control that entered this turn. (To proliferate, choose any number of permanents and/or players, then give each another counter of each kind already there.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TROMELL_SEYMOURS_BUTLER,
        "Tromell, Seymour's Butler",
        "{2}{G}",
        &["Elf", "Advisor"],
        2,
        3,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: creatures_you_control().other().token(false),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(1),
        condition: None,
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::Tap],
            vec![],
            Effect::Repeat {
                // Whoever controlled them, and whatever they were, as they
                // entered (ruling).
                times: count(
                    creatures_you_control()
                        .token(false)
                        .entered_zone_this_turn(),
                ),
                effect: Box::new(Effect::Proliferate),
            },
        )
        .with_text("{1}, {T}: Proliferate X times, where X is the number of nontoken creatures you control that entered this turn."),
    )
}

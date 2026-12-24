use crate::ids::DWALIN_WEAPONMASTER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Dwalin, Weaponmaster: First strike
// Whenever Dwalin enters or attacks, put a hone counter on each Equipment you control. (Each hone counter on an Equipment grants +1/+0 to equipped creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DWALIN_WEAPONMASTER,
        "Dwalin, Weaponmaster",
        "{1}{R/W}",
        &["Dwarf", "Warrior"],
        2,
        1,
    )
    .legendary()
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![],
            Effect::PutCounters {
                on: Objects::Matching(ObjectFilter::permanent().subtype("Equipment").you_control()),
                counter: CounterKind::hone(),
                count: Amount::Fixed(1),
            },
        )
        .with_text(
            "Whenever Dwalin enters or attacks, put a hone counter on each Equipment you control.",
        ),
    )
}

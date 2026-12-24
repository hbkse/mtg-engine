use crate::helpers::*;
use crate::ids::JENARA_ASURA_OF_WAR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;

// Jenara, Asura of War: Flying
// {1}{W}: Put a +1/+1 counter on Jenara.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JENARA_ASURA_OF_WAR,
        "Jenara, Asura of War",
        "{G}{W}{U}",
        &["Angel"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}")],
            vec![],
            put_counters(Objects::This, CounterKind::PlusOnePlusOne, 1),
        )
        .with_text("{1}{W}: Put a +1/+1 counter on Jenara."),
    )
}

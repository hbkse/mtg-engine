use crate::ids::NOBLE_HIERARCH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::ManaType;

// Noble Hierarch: Exalted (Whenever a creature you control attacks alone, that creature gets +1/+1 until end of turn.)
// {T}: Add {G}, {W}, or {U}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NOBLE_HIERARCH,
        "Noble Hierarch",
        "{G}",
        &["Human", "Druid"],
        0,
        1,
    )
    .with_ability(Ability::exalted())
    .with_ability(Ability::tap_for_mana_of_choice(&[
        ManaType::Green,
        ManaType::White,
        ManaType::Blue,
    ]))
}

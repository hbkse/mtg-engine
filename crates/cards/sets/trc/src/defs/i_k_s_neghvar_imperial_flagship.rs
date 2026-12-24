use crate::ids::I_K_S_NEGHVAR_IMPERIAL_FLAGSHIP;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// I.K.S. Negh'Var, Imperial Flagship: Klingons and Warriors you control have vigilance.
// Station (Tap another creature you control: Put charge counters equal to its power on this Spacecraft. Station only as a sorcery. It's an artifact creature at 10+.)
// 10+ | Flying, vigilance
pub fn card() -> CardDefinition {
    CardDefinition::artifact(
        I_K_S_NEGHVAR_IMPERIAL_FLAGSHIP,
        "I.K.S. Negh'Var, Imperial Flagship",
        "{3}",
    )
    .legendary()
    .with_subtypes(&["Spacecraft"])
    .with_pt(6, 6)
    // Any permanents of those types, not only creatures.
    .with_ability(Ability::grant(
        ObjectFilter::permanent()
            .subtype("Klingon")
            .subtype("Warrior")
            .you_control(),
        Keyword::Vigilance,
    ))
    .with_ability(Ability::station())
    .station_symbol(
        10,
        vec![
            Ability::Keyword(Keyword::Flying),
            Ability::Keyword(Keyword::Vigilance),
        ],
        true,
    )
}

use crate::ids::U_S_S_ENTERPRISE_E_SOVEREIGN;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// U.S.S. Enterprise-E, Sovereign: When U.S.S. Enterprise-E enters, destroy all tapped creatures.
// Station (Tap another creature you control: Put charge counters equal to its power on this Spacecraft. Station only as a sorcery. It's an artifact creature at 8+.)
// 8+ | Flying, vigilance
pub fn card() -> CardDefinition {
    CardDefinition::artifact(
        U_S_S_ENTERPRISE_E_SOVEREIGN,
        "U.S.S. Enterprise-E, Sovereign",
        "{3}{W}{W}",
    )
    .legendary()
    .with_subtypes(&["Spacecraft"])
    .with_pt(7, 7)
    .with_ability(
        Ability::when_enters(Effect::Destroy(Objects::Matching(
            ObjectFilter::creature().tapped(true),
        )))
        .with_text("When U.S.S. Enterprise-E enters, destroy all tapped creatures."),
    )
    .with_ability(Ability::station())
    .station_symbol(
        8,
        vec![
            Ability::Keyword(Keyword::Flying),
            Ability::Keyword(Keyword::Vigilance),
        ],
        true,
    )
}

use crate::ids::SIGARDA_HOST_OF_HERONS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Sigarda, Host of Herons: Flying, hexproof
// Spells and abilities your opponents control can't cause you to sacrifice permanents.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SIGARDA_HOST_OF_HERONS,
        "Sigarda, Host of Herons",
        "{2}{G}{W}{W}",
        &["Angel"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Hexproof])
    .with_ability(Ability::Static(StaticAbility::opponents_cant_cause_you_to(
        false, true,
    )))
}

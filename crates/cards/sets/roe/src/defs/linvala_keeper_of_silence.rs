use crate::ids::LINVALA_KEEPER_OF_SILENCE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Linvala, Keeper of Silence: Flying
// Activated abilities of creatures your opponents control can't be activated.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LINVALA_KEEPER_OF_SILENCE,
        "Linvala, Keeper of Silence",
        "{2}{W}{W}",
        &["Angel"],
        3,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::cant_be_activated(
        ObjectFilter::creature().opponent_controls(),
    )))
}

use crate::helpers::*;
use crate::ids::EMBERHEART_CHALLENGER;
use mtg_engine_core::ability::{Ability, Keyword::Haste};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayUntil;

// Emberheart Challenger: Haste
// Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// Valiant — Whenever this creature becomes the target of a spell or ability you control for the first time each turn, exile the top card of your library. Until end of turn, you may play that card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EMBERHEART_CHALLENGER,
        "Emberheart Challenger",
        "{1}{R}",
        &["Mouse", "Warrior"],
        2,
        2,
    )
    .with_keywords(&[Haste])
    .with_ability(Ability::prowess())
    .with_ability(valiant(
        vec![],
        may_play_top(1, None, PlayUntil::EndOfTurn),
        "Valiant — Whenever this creature becomes the target of a spell or ability you control for the first time each turn, exile the top card of your library. Until end of turn, you may play that card.",
    ))
}

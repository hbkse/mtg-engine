use crate::ids::WIZENED_SNITCHES;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ControllerFilter;

// Wizened Snitches: Flying
// Players play with the top card of their libraries revealed.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WIZENED_SNITCHES,
        "Wizened Snitches",
        "{3}{U}",
        &["Faerie", "Rogue"],
        1,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    // Rules 613.10 / 401.6: every player, its controller too.
    .with_ability(Ability::Static(StaticAbility::ForPlayers {
        players: ControllerFilter::Any,
        ability: Box::new(StaticAbility::PlayWithTopCardRevealed),
    }))
}

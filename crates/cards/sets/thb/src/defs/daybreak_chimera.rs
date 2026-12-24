use crate::ids::DAYBREAK_CHIMERA;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::mana::Color;

// Daybreak Chimera: This spell costs {X} less to cast, where X is your devotion to white.
// Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DAYBREAK_CHIMERA,
        "Daybreak Chimera",
        "{3}{W}{W}",
        &["Chimera"],
        3,
        3,
    )
    .with_ability(Ability::CostsLessBy(Amount::Devotion(vec![Color::White])))
    .with_keywords(&[Keyword::Flying])
}

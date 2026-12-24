use crate::helpers::*;
use crate::ids::GALLANT_PIE_WIELDER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Gallant Pie-Wielder: First strike
// Celebration — This creature has double strike as long as two or more nonland permanents entered the battlefield under your control this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GALLANT_PIE_WIELDER,
        "Gallant Pie-Wielder",
        "{2}{W}",
        &["Dwarf", "Knight"],
        2,
        3,
    )
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(self_static(
        celebration(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::DoubleStrike)),
        },
    ))
}

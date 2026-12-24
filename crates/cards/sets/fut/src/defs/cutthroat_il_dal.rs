use crate::helpers::*;
use crate::ids::CUTTHROAT_IL_DAL;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Cutthroat il-Dal: Hellbent — This creature has shadow as long as you have no cards in hand. (It can block or be blocked by only creatures with shadow.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CUTTHROAT_IL_DAL,
        "Cutthroat il-Dal",
        "{3}{B}",
        &["Human", "Rogue"],
        4,
        1,
    )
    .with_ability(Ability::as_long_as(
        hellbent(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Shadow)),
        },
    ))
}

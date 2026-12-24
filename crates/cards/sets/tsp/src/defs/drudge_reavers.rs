use crate::helpers::*;
use crate::ids::DRUDGE_REAVERS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Drudge Reavers: Flash (You may cast this spell any time you could cast an instant.)
// {B}: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRUDGE_REAVERS,
        "Drudge Reavers",
        "{3}{B}",
        &["Skeleton"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::activated(vec![mana("{B}")], vec![], Effect::regenerate(Objects::This))
            .with_text("{B}: Regenerate this creature."),
    )
}

use crate::helpers::*;
use crate::ids::UNWORTHY_DEAD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Unworthy Dead: {B}: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNWORTHY_DEAD,
        "Unworthy Dead",
        "{1}{B}",
        &["Phyrexian", "Skeleton"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(vec![mana("{B}")], vec![], Effect::regenerate(Objects::This))
            .with_text("{B}: Regenerate this creature."),
    )
}

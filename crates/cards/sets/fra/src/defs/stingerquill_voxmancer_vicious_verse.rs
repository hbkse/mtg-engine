use crate::helpers::*;
use crate::ids::STINGERQUILL_VOXMANCER_VICIOUS_VERSE;
use mtg_engine_core::card::CardDefinition;

// Stingerquill Voxmancer: At the beginning of your upkeep, if this creature isn't prepared, it becomes prepared.
// // Vicious Verse: Vicious Verse deals 1 damage to target opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STINGERQUILL_VOXMANCER_VICIOUS_VERSE,
        "Stingerquill Voxmancer",
        "{B/R}",
        &["Goblin", "Sorcerer"],
        1,
        2,
    )
    .with_ability(upkeep_prepare(
        "At the beginning of your upkeep, if this creature isn't prepared, it becomes prepared.",
    ))
    .with_prepare_spell(vicious_verse(STINGERQUILL_VOXMANCER_VICIOUS_VERSE))
}

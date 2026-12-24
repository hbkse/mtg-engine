use crate::ids::SKIRGE_FAMILIAR;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;

// Skirge Familiar: Flying
// Discard a card: Add {B}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKIRGE_FAMILIAR,
        "Skirge Familiar",
        "{4}{B}",
        &["Phyrexian", "Imp"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::mana_ability(
        vec![Cost::DiscardCard],
        Effect::add_mana(ManaType::Black),
    ))
}

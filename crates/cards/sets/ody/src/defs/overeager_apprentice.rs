use crate::helpers::*;
use crate::ids::OVEREAGER_APPRENTICE;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;

// Overeager Apprentice: Discard a card, Sacrifice this creature: Add {B}{B}{B}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OVEREAGER_APPRENTICE,
        "Overeager Apprentice",
        "{2}{B}",
        &["Human", "Minion"],
        1,
        2,
    )
    .with_ability(mana_ability(
        vec![Cost::DiscardCard, Cost::SacrificeThis],
        Effect::produce(ManaProduce::Fixed(vec![
            ManaType::Black,
            ManaType::Black,
            ManaType::Black,
        ])),
    ))
}

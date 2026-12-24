use crate::helpers::*;
use crate::ids::LILIANAS_CARESS;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;

// Liliana's Caress: Whenever an opponent discards a card, that player loses 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(LILIANAS_CARESS, "Liliana's Caress", "{1}{B}").with_ability(
        Ability::triggered(
            Trigger::discards(Who::Opponent),
            vec![],
            lose(2, PlayerRef::Triggering),
        )
        .with_text("Whenever an opponent discards a card, that player loses 2 life."),
    )
}

use crate::ids::GOBLIN_SPY;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// Goblin Spy: Play with the top card of your library revealed.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GOBLIN_SPY, "Goblin Spy", "{R}", &["Goblin", "Rogue"], 1, 1)
        .with_ability(Ability::Static(StaticAbility::PlayWithTopCardRevealed))
}

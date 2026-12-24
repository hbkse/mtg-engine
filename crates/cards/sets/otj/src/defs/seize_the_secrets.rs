use crate::helpers::*;
use crate::ids::SEIZE_THE_SECRETS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Seize the Secrets: This spell costs {1} less to cast if you've committed a crime this turn. (Targeting opponents, anything they control, and/or cards in their graveyards is a crime.)
// Draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SEIZE_THE_SECRETS, "Seize the Secrets", "{2}{U}")
        // Rules 700.13, 601.2f.
        .with_ability(Ability::CostsLess {
            amount: 1,
            per: None,
            condition: Some(committed_crime_this_turn()),
        })
        .spell(vec![], Effect::draw(2))
}

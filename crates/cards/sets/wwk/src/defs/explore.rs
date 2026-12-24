use crate::ids::EXPLORE;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Explore: You may play an additional land this turn.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EXPLORE, "Explore", "{1}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::this_turn_only(StaticAbility::AdditionalLand),
            Effect::draw(1),
        ]),
    )
}

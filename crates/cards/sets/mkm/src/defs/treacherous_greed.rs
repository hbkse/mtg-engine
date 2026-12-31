use crate::helpers::*;
use crate::ids::TREACHEROUS_GREED;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Treacherous Greed: As an additional cost to cast this spell, sacrifice a creature that dealt damage this turn.
// Draw three cards. Each opponent loses 3 life and you gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TREACHEROUS_GREED, "Treacherous Greed", "{1}{W}{B}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            creatures_you_control().that_dealt_damage_this_turn(),
        )))
        .spell(vec![], Effect::seq(vec![Effect::draw(3), drain(3)]))
}

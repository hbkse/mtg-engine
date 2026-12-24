use crate::helpers::*;
use crate::ids::EVISCERATORS_INSIGHT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Eviscerator's Insight: As an additional cost to cast this spell, sacrifice an artifact or creature.
// Draw two cards.
// Flashback {4}{B} (You may cast this card from your graveyard for its flashback cost and any additional costs. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(EVISCERATORS_INSIGHT, "Eviscerator's Insight", "{1}{B}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            artifact_or_creature(),
        )))
        .spell(vec![], Effect::draw(2))
        .with_ability(Ability::flashback("{4}{B}"))
}

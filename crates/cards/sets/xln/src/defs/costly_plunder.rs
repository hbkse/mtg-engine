use crate::helpers::*;
use crate::ids::COSTLY_PLUNDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Costly Plunder: As an additional cost to cast this spell, sacrifice an artifact or creature.
// Draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::instant(COSTLY_PLUNDER, "Costly Plunder", "{1}{B}")
        // Rule 601.2b: an additional cost.
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            artifact_or_creature(),
        )))
        .spell(vec![], Effect::draw(2))
}

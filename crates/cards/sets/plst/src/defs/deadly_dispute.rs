use crate::helpers::{artifact_or_creature, token};
use crate::ids::DEADLY_DISPUTE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Deadly Dispute: As an additional cost to cast this spell, sacrifice an artifact or creature.
// Draw two cards and create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::instant(DEADLY_DISPUTE, "Deadly Dispute", "{1}{B}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            artifact_or_creature(),
        )))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::draw(2),
                Effect::create_tokens(token("afr", token_ids::TREASURE), 1),
            ]),
        )
}

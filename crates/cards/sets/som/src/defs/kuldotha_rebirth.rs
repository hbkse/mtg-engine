use crate::helpers::*;
use crate::ids::KULDOTHA_REBIRTH;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Kuldotha Rebirth: As an additional cost to cast this spell, sacrifice an artifact.
// Create three 1/1 red Goblin creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(KULDOTHA_REBIRTH, "Kuldotha Rebirth", "{R}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            ObjectFilter::permanent().with_type(CardType::Artifact),
        )))
        .spell(
            vec![],
            mtg_engine_core::effect::Effect::create_tokens(
                token("som", token_ids::GOBLIN_1_1_RED),
                3,
            ),
        )
}

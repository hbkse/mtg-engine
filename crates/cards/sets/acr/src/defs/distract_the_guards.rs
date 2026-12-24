use crate::helpers::*;
use crate::ids::DISTRACT_THE_GUARDS;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Distract the Guards: Freerunning {1}{W} (You may cast this spell for its freerunning cost if you dealt combat damage to a player this turn with an Assassin or commander.)
// Create three 1/1 white Human Rogue creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DISTRACT_THE_GUARDS, "Distract the Guards", "{1}{W}{W}")
        .with_ability(Ability::freerunning("{1}{W}"))
        .spell(
            vec![],
            Effect::create_tokens(token("acr", token_ids::HUMAN_ROGUE_1_1_WHITE), 3),
        )
}

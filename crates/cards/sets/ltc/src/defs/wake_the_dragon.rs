use crate::helpers::*;
use crate::ids::WAKE_THE_DRAGON;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Wake the Dragon: Create a 6/6 black and red Dragon creature token with flying, menace, and "Whenever this token deals combat damage to a player, gain control of target artifact that player controls."
// Flashback {6}{B}{R} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WAKE_THE_DRAGON, "Wake the Dragon", "{4}{B}{R}")
        .spell(
            vec![],
            Effect::create_tokens(token("ltc", token_ids::DRAGON_6_6_BLACK_RED), 1),
        )
        .with_ability(Ability::flashback("{6}{B}{R}"))
}

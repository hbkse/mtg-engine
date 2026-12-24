use crate::helpers::*;
use crate::ids::GROUP_PROJECT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, KeywordCost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaCost;

// Group Project: Create a 2/2 red and white Spirit creature token.
// Flashback—Tap three untapped creatures you control. (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GROUP_PROJECT, "Group Project", "{1}{W}")
        .with_ability(Ability::Flashback(KeywordCost::Mana(ManaCost::default())))
        .with_ability(Ability::FlashbackAdditionalCost(Cost::tap_matching(
            creatures_you_control(),
            3,
        )))
        .spell(
            vec![],
            Effect::create_tokens(token("sos", token_ids::SPIRIT_2_2_WHITE_RED), 1),
        )
}

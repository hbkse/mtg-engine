use crate::helpers::*;
use crate::ids::BATTLE_SCREECH;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, KeywordCost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::{Color, ManaCost};

// Battle Screech: Create two 1/1 white Bird creature tokens with flying.
// Flashback—Tap three untapped white creatures you control. (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BATTLE_SCREECH, "Battle Screech", "{2}{W}{W}")
        .spell(
            vec![],
            Effect::create_tokens(token("dgm", token_ids::BIRD_1_1_WHITE), 2),
        )
        .with_ability(Ability::Flashback(KeywordCost::Mana(ManaCost::default())))
        .with_ability(Ability::FlashbackAdditionalCost(Cost::tap_matching(
            creatures_you_control().color(Color::White),
            3,
        )))
}

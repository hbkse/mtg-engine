use crate::helpers::*;
use crate::ids::RECRUIT_THE_WORTHY;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Recruit the Worthy: Buyback {3} (You may pay an additional {3} as you cast this spell. If you do, put this card into your hand as it resolves.)
// Create a 1/1 white Soldier creature token.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RECRUIT_THE_WORTHY, "Recruit the Worthy", "{W}")
        .with_ability(Ability::buyback("{3}"))
        .spell(
            vec![],
            Effect::create_tokens(token("mh1", token_ids::SOLDIER_1_1_WHITE), 1),
        )
}

use crate::helpers::*;
use crate::ids::INTO_THE_FAE_COURT;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Into the Fae Court: Draw three cards. Create a 1/1 blue Faerie creature token with flying and "This token can block only creatures with flying."
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(INTO_THE_FAE_COURT, "Into the Fae Court", "{3}{U}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::draw(3),
            Effect::create_tokens(
                token("woe", token_ids::FAERIE_1_1_BLUE_FLYING_THIS_CREATURE_CAN),
                1,
            ),
        ]),
    )
}

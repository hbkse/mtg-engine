use crate::helpers::*;
use crate::ids::RITE_OF_BELZENLOK;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Rite of Belzenlok: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I, II — Create two 0/1 black Cleric creature tokens.
// III — Create a 6/6 black Demon creature token with flying, trample, and "At the beginning of your upkeep, sacrifice another creature. If you can't, this token deals 6 damage to you."
pub fn card() -> CardDefinition {
    CardDefinition::saga(RITE_OF_BELZENLOK, "Rite of Belzenlok", "{2}{B}{B}")
        .with_ability(
            Ability::chapter(
                &[1, 2],
                vec![],
                Effect::create_tokens(token("dom", token_ids::CLERIC_0_1_BLACK), 2),
            )
            .with_text("I, II — Create two 0/1 black Cleric creature tokens."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![],
                Effect::create_tokens(
                    token("dom", token_ids::DEMON_6_6_BLACK_FLYING_TRAMPLE_AT_THE),
                    1,
                ),
            )
            .with_text("III — Create a 6/6 black Demon creature token with flying, trample, and \"At the beginning of your upkeep, sacrifice another creature. If you can't, this token deals 6 damage to you.\""),
        )
}

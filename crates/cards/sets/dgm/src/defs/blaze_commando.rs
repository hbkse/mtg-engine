use crate::helpers::*;
use crate::ids::BLAZE_COMMANDO;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Blaze Commando: Whenever an instant or sorcery spell you control deals damage, create two 1/1 red and white Soldier creature tokens with haste.
pub fn card() -> CardDefinition {
    // Rule 603.2c: once for each time the spell "deals" damage, however
    // many recipients; damage another object deals doesn't count.
    CardDefinition::creature(BLAZE_COMMANDO, "Blaze Commando", "{3}{R}{W}", &["Minotaur", "Soldier"], 5, 3).with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                instant_or_sorcery_spell().you_control(),
                None,
                DamageRecipient::Anything,
            ),
            vec![],
            Effect::create_tokens(
                token("dgm", token_ids::SOLDIER_1_1_WHITE_RED).with_keywords(&[Keyword::Haste]),
                2,
            ),
        )
        .with_text("Whenever an instant or sorcery spell you control deals damage, create two 1/1 red and white Soldier creature tokens with haste."),
    )
}

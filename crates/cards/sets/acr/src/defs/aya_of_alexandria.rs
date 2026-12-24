use crate::helpers::*;
use crate::ids::AYA_OF_ALEXANDRIA;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Aya of Alexandria: Menace, lifelink
// Whenever a historic creature you control deals combat damage to a player, create a 1/1 black Assassin creature token with menace. (Artifacts, legendaries, and Sagas are historic.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(AYA_OF_ALEXANDRIA, "Aya of Alexandria", "{2}{R}{W}", &["Human", "Assassin"], 4, 3)
        .legendary()
        .with_keywords(&[Keyword::Menace, Keyword::Lifelink])
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    creatures_you_control().historic(),
                    Some(true),
                    DamageRecipient::Player(Who::Any),
                ),
                vec![],
                Effect::create_tokens(token("acr", token_ids::ASSASSIN_1_1_BLACK_MENACE), 1),
            )
            .with_text("Whenever a historic creature you control deals combat damage to a player, create a 1/1 black Assassin creature token with menace."),
        )
}

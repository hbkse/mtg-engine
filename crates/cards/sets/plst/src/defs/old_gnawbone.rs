use crate::helpers::*;
use crate::ids::OLD_GNAWBONE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Old Gnawbone: Flying
// Whenever a creature you control deals combat damage to a player, create that many Treasure tokens.
pub fn card() -> CardDefinition {
    CardDefinition::creature(OLD_GNAWBONE, "Old Gnawbone", "{5}{G}{G}", &["Dragon"], 7, 7)
        .legendary()
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    creatures_you_control(),
                    Some(true),
                    DamageRecipient::Player(Who::Any),
                ),
                vec![],
                Effect::create_tokens_for(
                    PlayerRef::Controller,
                    token("afr", token_ids::TREASURE),
                    Amount::EventAmount,
                ),
            )
            .with_text("Whenever a creature you control deals combat damage to a player, create that many Treasure tokens."),
        )
}

use crate::helpers::*;
use crate::ids::SHROOFUS_SPROUTSIRE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Shroofus Sproutsire: Trample
// Whenever a Saproling you control deals combat damage to a player, create that many 1/1 green Saproling creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHROOFUS_SPROUTSIRE,
        "Shroofus Sproutsire",
        "{2}{G}",
        &["Saproling"],
        1,
        1,
    )
    .legendary()
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::permanent().subtype("Saproling").you_control(),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("plst", token_ids::SAPROLING),
                Amount::EventAmount,
            ),
        )
        .with_text("Whenever a Saproling you control deals combat damage to a player, create that many 1/1 green Saproling creature tokens."),
    )
}

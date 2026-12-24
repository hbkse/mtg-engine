use crate::helpers::*;
use crate::ids::TIVIT_SELLER_OF_SECRETS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Flying, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;

// Tivit, Seller of Secrets: Flying, ward {3}
// Council's dilemma — Whenever Tivit enters or deals combat damage to a player, starting with you, each player votes for evidence or bribery. For each evidence vote, investigate. For each bribery vote, create a Treasure token.
// While voting, you may vote an additional time. (The votes can be for different choices or for the same choice.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TIVIT_SELLER_OF_SECRETS,
        "Tivit, Seller of Secrets",
        "{3}{W}{U}{B}",
        &["Sphinx", "Rogue"],
        6,
        6,
    )
    .legendary()
    .with_keywords(&[Flying])
    .with_ability(Ability::ward("{3}", 0))
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::this_enters(),
                Trigger::this_deals_combat_damage_to_player(),
            ]),
            vec![],
            Effect::seq(vec![
                Effect::vote(&["evidence", "bribery"]),
                Effect::investigate_by(PlayerRef::Controller, Amount::votes(0)),
                Effect::create_tokens_for(PlayerRef::Controller, token("snc", token_ids::TREASURE), Amount::votes(1)),
            ]),
        )
        .with_text("Council's dilemma — Whenever Tivit enters or deals combat damage to a player, starting with you, each player votes for evidence or bribery. For each evidence vote, investigate. For each bribery vote, create a Treasure token."),
    )
    .with_ability(Ability::Static(StaticAbility::may_vote_additional_time()))
}

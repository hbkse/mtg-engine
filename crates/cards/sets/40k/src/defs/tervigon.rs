use crate::helpers::*;
use crate::ids::TERVIGON;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Trample, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Tervigon: Ravenous (This creature enters with X +1/+1 counters on it. If X is 5 or more, draw a card when it enters.)
// Trample
// Spawn Termagants — Whenever this creature deals combat damage to a player, create that many 1/1 green Tyranid creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TERVIGON, "Tervigon", "{X}{1}{G}", &["Tyranid"], 0, 0)
        .ravenous()
        .with_keywords(&[Trample])
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::create_tokens_for(
                    PlayerRef::Controller,
                    token("40k", token_ids::TYRANID_1_1_GREEN),
                    Amount::EventAmount,
                ),
            )
            .with_text("Spawn Termagants — Whenever this creature deals combat damage to a player, create that many 1/1 green Tyranid creature tokens."),
        )
}

use crate::helpers::*;
use crate::ids::FALCON_AND_REDWING;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};

// Falcon and Redwing: Flying
// Whenever Falcon and Redwing deal combat damage to a player, create that many 1/1 white Bird creature tokens with flying, then put a +1/+1 counter on Falcon and Redwing.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FALCON_AND_REDWING,
        "Falcon and Redwing",
        "{2}{W}",
        &["Human", "Bird", "Hero"],
        1,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::seq(vec![
                Effect::create_tokens_for(
                    PlayerRef::Controller,
                    token("msc", token_ids::BIRD_1_1_WHITE),
                    Amount::EventAmount,
                ),
                plus_one_counter(Objects::This),
            ]),
        )
        .with_text("Whenever Falcon and Redwing deal combat damage to a player, create that many 1/1 white Bird creature tokens with flying, then put a +1/+1 counter on Falcon and Redwing."),
    )
}

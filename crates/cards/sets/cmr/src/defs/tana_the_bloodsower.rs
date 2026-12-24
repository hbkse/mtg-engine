use crate::helpers::*;
use crate::ids::TANA_THE_BLOODSOWER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Tana, the Bloodsower: Trample
// Whenever Tana deals combat damage to a player, create that many 1/1 green Saproling creature tokens.
// Partner (You can have two commanders if both have partner.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TANA_THE_BLOODSOWER,
        "Tana, the Bloodsower",
        "{2}{R}{G}",
        &["Elf", "Druid"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Trample, Keyword::Partner])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("c16", token_ids::SAPROLING),
                Amount::EventAmount,
            ),
        )
        .with_text(
            "Whenever Tana deals combat damage to a player, create that many 1/1 green Saproling creature tokens.",
        ),
    )
}

use crate::helpers::*;
use crate::ids::ELSHA_THREEFOLD_MASTER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Elsha, Threefold Master: Trample
// Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// Whenever Elsha deals combat damage to a player, create that many 1/1 white Monk creature tokens with prowess.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ELSHA_THREEFOLD_MASTER, "Elsha, Threefold Master", "{U}{R}{W}", &["Djinn", "Monk"], 1, 1)
        .legendary()
        .with_keywords(&[Keyword::Trample])
        .with_ability(Ability::prowess())
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::create_tokens_for(
                    PlayerRef::Controller,
                    token("tdm", token_ids::MONK_1_1_WHITE),
                    Amount::EventAmount,
                ),
            )
            .with_text("Whenever Elsha deals combat damage to a player, create that many 1/1 white Monk creature tokens with prowess."),
        )
}

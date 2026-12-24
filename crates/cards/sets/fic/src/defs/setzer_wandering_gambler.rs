use crate::helpers::*;
use crate::ids::SETZER_WANDERING_GAMBLER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Setzer, Wandering Gambler: When Setzer enters, create The Blackjack, a legendary 3/3 colorless Vehicle artifact token with flying and crew 2.
// Whenever a Vehicle you control deals combat damage to a player, flip a coin.
// Whenever you win a coin flip, create two tapped Treasure tokens.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SETZER_WANDERING_GAMBLER, "Setzer, Wandering Gambler", "{1}{B}{R}", &["Human", "Rogue", "Pilot"], 2, 2)
        .legendary()
        .with_ability(
            Ability::when_enters(Effect::create_tokens(token("fic", token_ids::THE_BLACKJACK), 1))
                .with_text("When Setzer enters, create The Blackjack, a legendary 3/3 colorless Vehicle artifact token with flying and crew 2."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::permanent().subtype("Vehicle").you_control(),
                    Some(true),
                    DamageRecipient::Player(Who::Any),
                ),
                vec![],
                Effect::flip_coin(None, None),
            )
            .with_text("Whenever a Vehicle you control deals combat damage to a player, flip a coin."),
        )
        .with_ability(
            // Rules 705.2-705.3: each flip won.
            Ability::triggered(
                Trigger::On(EventFilter::won_flip(Who::You, true)),
                vec![],
                Effect::create_tokens(token("fic", token_ids::TREASURE), 2).tapped(),
            )
            .with_text("Whenever you win a coin flip, create two tapped Treasure tokens."),
        )
}

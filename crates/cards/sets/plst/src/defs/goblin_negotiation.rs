use crate::helpers::*;
use crate::ids::GOBLIN_NEGOTIATION;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Goblin Negotiation: Goblin Negotiation deals X damage to target creature. Create a number of 1/1 red Goblin creature tokens equal to the amount of excess damage dealt to that creature this way.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GOBLIN_NEGOTIATION, "Goblin Negotiation", "{X}{R}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::X,
            }
            .named("damaged"),
            Effect::CreateTokens {
                player: PlayerRef::Controller,
                token: Box::new(token("fdn", token_ids::GOBLIN_1_1_RED)),
                count: Amount::excess_named("damaged"),
                tapped: false,
                counters: vec![],
                attached_to: None,
            },
        ]),
    )
}

use crate::helpers::*;
use crate::ids::HELL_TO_PAY;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Hell to Pay: Hell to Pay deals X damage to target creature. Create a number of tapped Treasure tokens equal to the amount of excess damage dealt to that creature this way.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HELL_TO_PAY, "Hell to Pay", "{X}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::X,
            }
            .named("damaged"),
            // Rule 120.4b: damage beyond lethal.
            Effect::CreateTokens {
                player: PlayerRef::Controller,
                token: Box::new(token("otj", token_ids::TREASURE)),
                count: Amount::excess_named("damaged"),
                tapped: true,
                counters: vec![],
                attached_to: None,
            },
        ]),
    )
}

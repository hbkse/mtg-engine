use crate::helpers::*;
use crate::ids::CORRUPT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Corrupt: Corrupt deals damage to any target equal to the number of Swamps you control. You gain life equal to the damage dealt this way.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CORRUPT, "Corrupt", "{5}{B}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: count(ObjectFilter::permanent().subtype("Swamp").you_control()),
            }
            .named("damaged"),
            // Rule 120.3: the damage actually dealt.
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::named("damaged"),
            },
        ]),
    )
}

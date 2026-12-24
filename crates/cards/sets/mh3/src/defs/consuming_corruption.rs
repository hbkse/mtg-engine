use crate::helpers::*;
use crate::ids::CONSUMING_CORRUPTION;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Consuming Corruption: Consuming Corruption deals X damage to target creature or planeswalker and you gain X life, where X is the number of Swamps you control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CONSUMING_CORRUPTION, "Consuming Corruption", "{B}{B}").spell(
        vec![TargetSpec::creature_or_planeswalker()],
        Effect::seq(vec![
            // Rule 608.2h: X is determined once.
            Effect::call_amount(
                "x",
                count(ObjectFilter::permanent().subtype("Swamp").you_control()),
            ),
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::named("x"),
            },
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::named("x"),
            },
        ]),
    )
}

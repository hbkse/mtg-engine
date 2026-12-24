use crate::helpers::*;
use crate::ids::LIE_IN_WAIT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Lie in Wait: Return target creature card from your graveyard to your hand. Lie in Wait deals damage equal to that card's power to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(LIE_IN_WAIT, "Lie in Wait", "{B}{G}{U}").spell(
        vec![
            TargetSpec::object(creature_card_in_your_graveyard()),
            TargetSpec::creature(),
        ],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)),
            // Rule 608.2h: the returned card's power as it last existed
            // in the graveyard.
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(1),
                amount: Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::Power,
                },
            },
        ]),
    )
}

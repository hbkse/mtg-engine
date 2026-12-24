use crate::helpers::*;
use crate::ids::DOMRIS_AMBUSH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Domri's Ambush: Put a +1/+1 counter on target creature you control. Then that creature deals damage equal to its power to target creature or planeswalker you don't control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DOMRIS_AMBUSH, "Domri's Ambush", "{R}{G}").spell(
        vec![
            TargetSpec::object(creatures_you_control()),
            TargetSpec::object(creature_or_planeswalker().opponent_controls()),
        ],
        Effect::seq(vec![
            plus_one_counter(Objects::Target(0)),
            Effect::DealDamage {
                from: Objects::Target(0),
                to: DamageTo::Target(1),
                amount: Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::Power,
                },
            },
        ]),
    )
}

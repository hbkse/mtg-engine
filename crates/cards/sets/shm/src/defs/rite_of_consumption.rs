use crate::helpers::*;
use crate::ids::RITE_OF_CONSUMPTION;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::TargetSpec;

// Rite of Consumption: As an additional cost to cast this spell, sacrifice a creature.
// Rite of Consumption deals damage equal to the sacrificed creature's power to target player or planeswalker. You gain life equal to the damage dealt this way.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RITE_OF_CONSUMPTION, "Rite of Consumption", "{1}{B}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            creatures_you_control(),
        )))
        .spell(
            vec![TargetSpec::player_or_planeswalker()],
            Effect::seq(vec![
                Effect::DealDamage {
                    from: Objects::This,
                    to: mtg_engine_core::effect::DamageTo::Target(0),
                    amount: Amount::Quantity {
                        of: Objects::PaidForCost,
                        what: Quantity::Power,
                    },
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

use crate::helpers::*;
use crate::ids::SEVERED_STRANDS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Severed Strands: As an additional cost to cast this spell, sacrifice a creature.
// You gain life equal to the sacrificed creature's toughness. Destroy target creature an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SEVERED_STRANDS, "Severed Strands", "{1}{B}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            creatures_you_control(),
        )))
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::creature().opponent_controls(),
            )],
            Effect::seq(vec![
                // Its toughness as it last existed on the battlefield (608.2h).
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Quantity {
                        of: Objects::PaidForCost,
                        what: Quantity::Toughness,
                    },
                },
                Effect::Destroy(Objects::Target(0)),
            ]),
        )
}

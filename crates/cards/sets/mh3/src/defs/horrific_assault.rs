use crate::helpers::*;
use crate::ids::HORRIFIC_ASSAULT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Horrific Assault: Target creature you control deals damage equal to its power to target creature or planeswalker you don't control. If you control an Eldrazi, you gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HORRIFIC_ASSAULT, "Horrific Assault", "{G}").spell(
        vec![
            TargetSpec::creature().you_control(),
            TargetSpec::object(creature_or_planeswalker().opponent_controls()),
        ],
        Effect::seq(vec![
            deals_its(0, 1, Quantity::Power),
            // "An Eldrazi": any permanent of that subtype (rule 109.2).
            Effect::when(
                you_control_one(ObjectFilter::permanent().subtype("Eldrazi")),
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Fixed(3),
                },
            ),
        ]),
    )
}

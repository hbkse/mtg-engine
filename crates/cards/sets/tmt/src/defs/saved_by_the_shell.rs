use crate::helpers::*;
use crate::ids::SAVED_BY_THE_SHELL;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Saved by the Shell: This spell costs {1} less to cast if you control a Turtle.
// Put a +1/+1 counter on target creature you control. It gains trample, hexproof, and indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SAVED_BY_THE_SHELL, "Saved by the Shell", "{1}{G}")
        .with_ability(Ability::CostsLess {
            amount: 1,
            per: None,
            condition: Some(you_control_one(
                ObjectFilter::permanent().subtype("Turtle").you_control(),
            )),
        })
        .spell(
            vec![TargetSpec::creature().you_control()],
            Effect::seq(vec![
                plus_counter(0),
                Effect::gain_keyword(Objects::Target(0), Trample),
                Effect::gain_keyword(Objects::Target(0), Hexproof),
                Effect::gain_keyword(Objects::Target(0), Indestructible),
            ]),
        )
}

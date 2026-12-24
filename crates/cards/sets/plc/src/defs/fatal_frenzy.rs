use crate::helpers::*;
use crate::ids::FATAL_FRENZY;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Fatal Frenzy: Until end of turn, target creature you control gains trample and gets +X/+0, where X is its power. Sacrifice it at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FATAL_FRENZY, "Fatal Frenzy", "{2}{R}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().you_control())],
        Effect::seq(vec![
            Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
            // Rule 608.2h: X is its power as the spell resolves.
            Effect::Pump {
                what: Objects::Target(0),
                power: Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::Power,
                },
                toughness: Amount::Fixed(0),
            },
            at_next_end_step(Effect::sacrifice(Objects::Target(0))),
        ]),
    )
}

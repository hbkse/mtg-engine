use crate::helpers::*;
use crate::ids::STRENGTH_IN_NUMBERS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Strength in Numbers: Until end of turn, target creature gains trample and gets +X/+X, where X is the number of attacking creatures.
pub fn card() -> CardDefinition {
    CardDefinition::instant(STRENGTH_IN_NUMBERS, "Strength in Numbers", "{1}{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            // Rule 608.2h: X is counted as the spell resolves.
            Effect::Pump {
                what: Objects::Target(0),
                power: count(ObjectFilter::creature().attacking()),
                toughness: count(ObjectFilter::creature().attacking()),
            },
            Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
        ]),
    )
}

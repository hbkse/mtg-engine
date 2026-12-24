use crate::helpers::*;
use crate::ids::NATURES_WAY;
use mtg_engine_core::ability::Keyword::{Trample, Vigilance};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Nature's Way: Target creature you control gains vigilance and trample until end of turn. It deals damage equal to its power to target creature you don't control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(NATURES_WAY, "Nature's Way", "{1}{G}").spell(
        vec![
            TargetSpec::creature().you_control(),
            TargetSpec::creature().opponent_controls(),
        ],
        Effect::seq(vec![
            Effect::gain_keyword(Objects::Target(0), Vigilance),
            Effect::gain_keyword(Objects::Target(0), Trample),
            deals_its(0, 1, Quantity::Power),
        ]),
    )
}

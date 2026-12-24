use crate::helpers::*;
use crate::ids::DIPLOMATIC_RELATIONS;
use mtg_engine_core::ability::Keyword::Vigilance;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Diplomatic Relations: Target creature you control gets +1/+0 and gains vigilance until end of turn. It deals damage equal to its power to target creature an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DIPLOMATIC_RELATIONS, "Diplomatic Relations", "{2}{G}").spell(
        vec![
            TargetSpec::object(creatures_you_control()),
            TargetSpec::object(opponents_creature()),
        ],
        Effect::seq(vec![
            Effect::pump(0, 1, 0),
            Effect::gain_keyword(Objects::Target(0), Vigilance),
            deals_its(0, 1, Quantity::Power),
        ]),
    )
}

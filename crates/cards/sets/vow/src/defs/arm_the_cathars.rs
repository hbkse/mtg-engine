use crate::ids::ARM_THE_CATHARS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Arm the Cathars: Until end of turn, target creature gets +3/+3, up to one other target creature gets +2/+2, and up to one other target creature gets +1/+1. Those creatures gain vigilance until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ARM_THE_CATHARS, "Arm the Cathars", "{1}{W}{W}").spell(
        vec![
            TargetSpec::creature(),
            TargetSpec::object(ObjectFilter::creature().other_than_target(0)).optional(),
            TargetSpec::object(
                ObjectFilter::creature()
                    .other_than_target(0)
                    .other_than_target(1),
            )
            .optional(),
        ],
        Effect::seq(vec![
            Effect::pump(0, 3, 3),
            Effect::pump(1, 2, 2),
            Effect::pump(2, 1, 1),
            Effect::gain_keyword(Objects::EachTarget, Keyword::Vigilance),
        ]),
    )
}

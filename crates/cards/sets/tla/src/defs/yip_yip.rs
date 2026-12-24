use crate::helpers::creatures_you_control;
use crate::ids::YIP_YIP;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Yip Yip!: Target creature you control gets +2/+2 until end of turn. If that creature is an Ally, it also gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(YIP_YIP, "Yip Yip!", "{W}")
        .with_subtypes(&["Lesson"])
        .spell(
            vec![TargetSpec::object(creatures_you_control())],
            Effect::seq(vec![
                Effect::pump(0, 2, 2),
                Effect::when(
                    Condition::Matches {
                        what: Objects::Target(0),
                        filter: ObjectFilter::creature().subtype("Ally"),
                    },
                    Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
                ),
            ]),
        )
}

use crate::ids::THWIP;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Thwip!: Target creature gets +2/+2 and gains flying until end of turn. If it's a Spider, you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(THWIP, "Thwip!", "{W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 2, 2),
            Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
            Effect::when(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::permanent().subtype("Spider"),
                },
                Effect::gain_life(2),
            ),
        ]),
    )
}

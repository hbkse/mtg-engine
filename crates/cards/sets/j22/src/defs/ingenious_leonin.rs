use crate::helpers::*;
use crate::ids::INGENIOUS_LEONIN;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ingenious Leonin: {3}{W}: Put a +1/+1 counter on another target attacking creature you control. If that creature is a Cat, it gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INGENIOUS_LEONIN,
        "Ingenious Leonin",
        "{4}{W}",
        &["Cat", "Soldier"],
        4,
        4,
    )
    .with_ability(Ability::activated(
        vec![mana("{3}{W}")],
        vec![TargetSpec::object(
            creatures_you_control().attacking().other(),
        )],
        Effect::seq(vec![
            plus_counter(0),
            Effect::when(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::in_zone(mtg_engine_core::target::FilterZone::Any)
                        .subtype("Cat"),
                },
                Effect::gain_keyword(Objects::Target(0), FirstStrike),
            ),
        ]),
    ).with_text("{3}{W}: Put a +1/+1 counter on another target attacking creature you control. If that creature is a Cat, it gains first strike until end of turn. (It deals combat damage before creatures without first strike.)"))
}

use crate::helpers::*;
use crate::ids::ELDRAZI_LINEBREAKER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Eldrazi Linebreaker: Devoid (This card has no color.)
// Trample
// At the beginning of combat on your turn, target creature you control gains haste and gets +X/+0 until end of turn, where X is the number of Eldrazi you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELDRAZI_LINEBREAKER,
        "Eldrazi Linebreaker",
        "{1}{C}{R}",
        &["Eldrazi"],
        3,
        3,
    )
    .devoid()
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::creature().you_control()],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
                // Rule 608.2h: X is computed once, as it resolves.
                Effect::Pump {
                    what: Objects::Target(0),
                    power: count(ObjectFilter::permanent().subtype("Eldrazi").you_control()),
                    toughness: Amount::Fixed(0),
                },
            ]),
        )
        .with_text("At the beginning of combat on your turn, target creature you control gains haste and gets +X/+0 until end of turn, where X is the number of Eldrazi you control."),
    )
}

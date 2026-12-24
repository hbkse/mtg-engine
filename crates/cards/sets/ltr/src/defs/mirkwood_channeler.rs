use crate::helpers::*;
use crate::ids::MIRKWOOD_CHANNELER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Mirkwood Channeler: At the beginning of combat on your turn, target Elf you control gains trample and gets +X/+X until end of turn, where X is the number of Forests you control.
pub fn card() -> CardDefinition {
    let forests = || count(ObjectFilter::permanent().subtype("Forest").you_control());
    CardDefinition::creature(MIRKWOOD_CHANNELER, "Mirkwood Channeler", "{3}{G}", &["Elf", "Druid"], 3, 3).with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Elf").you_control(),
            )],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
                Effect::Pump {
                    what: Objects::Target(0),
                    power: forests(),
                    toughness: forests(),
                },
            ]),
        )
        .with_text("At the beginning of combat on your turn, target Elf you control gains trample and gets +X/+X until end of turn, where X is the number of Forests you control."),
    )
}

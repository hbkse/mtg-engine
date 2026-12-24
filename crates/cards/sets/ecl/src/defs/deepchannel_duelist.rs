use crate::ids::DEEPCHANNEL_DUELIST;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Deepchannel Duelist: At the beginning of your end step, untap target Merfolk you control.
// Other Merfolk you control get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEEPCHANNEL_DUELIST,
        "Deepchannel Duelist",
        "{W}{U}",
        &["Merfolk", "Soldier"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::End, Who::You),
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Merfolk").you_control(),
            )],
            Effect::Untap(Objects::Target(0)),
        )
        .with_text("At the beginning of your end step, untap target Merfolk you control."),
    )
    .with_ability(Ability::anthem(
        ObjectFilter::permanent()
            .subtype("Merfolk")
            .you_control()
            .other(),
        1,
        1,
    ))
}

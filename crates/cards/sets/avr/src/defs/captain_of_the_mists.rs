use crate::helpers::*;
use crate::ids::CAPTAIN_OF_THE_MISTS;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Captain of the Mists: Whenever another Human you control enters, untap this creature.
// {1}{U}, {T}: You may tap or untap target permanent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CAPTAIN_OF_THE_MISTS,
        "Captain of the Mists",
        "{2}{U}",
        &["Human", "Wizard"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .you_control()
                    .subtype("Human")
                    .other(),
            ),
            vec![],
            Effect::Untap(Objects::This),
        )
        .with_text("Whenever another Human you control enters, untap this creature."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{U}"), Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::permanent())],
            Effect::Optional {
                effect: Box::new(Effect::ChoiceOf(vec![
                    Effect::Tap(Objects::Target(0)),
                    Effect::Untap(Objects::Target(0)),
                ])),
            },
        )
        .with_text("{1}{U}, {T}: You may tap or untap target permanent."),
    )
}

use crate::helpers::*;
use crate::ids::FAR_TRAVELER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Far Traveler: Commander creatures you own have "At the beginning of your end step, exile up to one target tapped creature you control, then return it to the battlefield under its owner's control."
pub fn card() -> CardDefinition {
    background(FAR_TRAVELER, "Far Traveler", "{2}{W}").with_ability(commander_creatures_have(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![TargetSpec::object(creatures_you_control().tapped(true)).optional()],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)).named("exiled"),
                Effect::PutOntoBattlefield {
                    what: Objects::named("exiled"),
                    owner_controls: true,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                },
            ]),
        )
        .with_text("At the beginning of your end step, exile up to one target tapped creature you control, then return it to the battlefield under its owner's control."),
    ))
}

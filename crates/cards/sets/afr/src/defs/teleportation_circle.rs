use crate::helpers::*;
use crate::ids::TELEPORTATION_CIRCLE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Teleportation Circle: At the beginning of your end step, exile up to one target artifact or creature you control, then return that card to the battlefield under its owner's control.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(TELEPORTATION_CIRCLE, "Teleportation Circle", "{3}{W}").with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![TargetSpec::object(artifact_or_creature().you_control()).optional()],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)).named("exiled"),
                // Rule 400.7: the returned card is a new object.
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
        .with_text("At the beginning of your end step, exile up to one target artifact or creature you control, then return that card to the battlefield under its owner's control."),
    )
}

use crate::helpers::*;
use crate::ids::CHIEF_KYLE_TRANSPORTER_TECH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Chief Kyle, Transporter Tech: Landfall — Whenever a land you control enters, exile up to one other target creature you control. Return that card to the battlefield under its owner's control at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHIEF_KYLE_TRANSPORTER_TECH,
        "Chief Kyle, Transporter Tech",
        "{2}{W}{U}",
        &["Human", "Artificer"],
        3,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            landfall(),
            vec![TargetSpec::creature().you_control().other().optional()],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)),
                // "That card": the target, as the card it became in exile (603.7c).
                at_next_end_step(Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: true,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                }),
            ]),
        )
        .with_text("Landfall — Whenever a land you control enters, exile up to one other target creature you control. Return that card to the battlefield under its owner's control at the beginning of the next end step."),
    )
}

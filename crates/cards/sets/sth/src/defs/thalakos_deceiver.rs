use crate::helpers::*;
use crate::ids::THALAKOS_DECEIVER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Thalakos Deceiver: Shadow (This creature can block or be blocked by only creatures with shadow.)
// Whenever this creature attacks and isn't blocked, you may sacrifice it. If you do, gain control of target creature. (This effect lasts indefinitely.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THALAKOS_DECEIVER,
        "Thalakos Deceiver",
        "{3}{U}",
        &["Thalakos", "Wizard"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Shadow])
    .with_ability(
        Ability::triggered(
            Trigger::AttacksAndIsntBlocked(ObjectFilter::attached_self()),
            vec![TargetSpec::creature()],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: ObjectFilter::attached_self(),
                },
                then: Some(Box::new(Effect::GainControl {
                    what: Objects::Target(0),
                    player: PlayerRef::Controller,
                    until_end_of_turn: false,
                })),
                otherwise: None,
            },
        )
        .with_text("Whenever this creature attacks and isn't blocked, you may sacrifice it. If you do, gain control of target creature."),
    )
}

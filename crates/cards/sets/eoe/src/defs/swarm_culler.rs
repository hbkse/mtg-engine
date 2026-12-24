use crate::helpers::*;
use crate::ids::SWARM_CULLER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Swarm Culler: Flying
// Whenever this creature becomes tapped, you may sacrifice another creature or artifact. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SWARM_CULLER,
        "Swarm Culler",
        "{3}{B}",
        &["Insect", "Warrior"],
        2,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::becomes_tapped(ObjectFilter::attached_self()),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: artifact_or_creature().you_control().other(),
                },
                then: Some(Box::new(Effect::draw(1))),
                otherwise: None,
            },
        )
        .with_text("Whenever this creature becomes tapped, you may sacrifice another creature or artifact. If you do, draw a card."),
    )
}

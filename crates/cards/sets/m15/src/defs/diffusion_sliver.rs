use crate::helpers::*;
use crate::ids::DIFFUSION_SLIVER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Diffusion Sliver: Whenever a Sliver creature you control becomes the target of a spell or ability an opponent controls, counter that spell or ability unless its controller pays {2}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DIFFUSION_SLIVER,
        "Diffusion Sliver",
        "{1}{U}",
        &["Sliver"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::targeted(
                ObjectFilter::creature().subtype("Sliver").you_control(),
                Who::Opponent,
            ),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Triggering,
                cost: ResolutionCost::Mana {
                    mana: cost("{2}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::counter(Objects::Triggering))),
            },
        )
        .with_text("Whenever a Sliver creature you control becomes the target of a spell or ability an opponent controls, counter that spell or ability unless its controller pays {2}."),
    )
}

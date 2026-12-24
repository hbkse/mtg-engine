use crate::helpers::*;
use crate::ids::MIRRORWORKS;
use mtg_engine_core::ability::{Ability, CopyExceptions, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Mirrorworks: Whenever another nontoken artifact you control enters, you may pay {2}. If you do, create a token that's a copy of that artifact.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MIRRORWORKS, "Mirrorworks", "{5}").with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .token(false)
                    .you_control()
                    .other(),
            ),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{2}"),
                    life: 0,
                },
                then: Some(Box::new(token_copy(
                    Objects::Triggering,
                    CopyExceptions::default(),
                ))),
                otherwise: None,
            },
        )
        .with_text("Whenever another nontoken artifact you control enters, you may pay {2}. If you do, create a token that's a copy of that artifact."),
    )
}

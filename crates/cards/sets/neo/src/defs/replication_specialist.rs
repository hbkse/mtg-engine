use crate::helpers::*;
use crate::ids::REPLICATION_SPECIALIST;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Replication Specialist: Flying
// Whenever a nontoken artifact you control enters, you may pay {1}{U}. If you do, create a token that's a copy of that artifact.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        REPLICATION_SPECIALIST,
        "Replication Specialist",
        "{4}{U}",
        &["Moonfolk", "Artificer"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .token(false)
                    .you_control(),
            ),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}{U}"),
                    life: 0,
                },
                then: Some(Box::new(token_copy(
                    Objects::Triggering,
                    CopyExceptions::default(),
                ))),
                otherwise: None,
            },
        )
        .with_text("Whenever a nontoken artifact you control enters, you may pay {1}{U}. If you do, create a token that's a copy of that artifact."),
    )
}

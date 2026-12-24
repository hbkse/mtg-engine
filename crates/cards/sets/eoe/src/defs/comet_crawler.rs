use crate::helpers::*;
use crate::ids::COMET_CRAWLER;
use mtg_engine_core::ability::{Ability, Keyword::Lifelink, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};

// Comet Crawler: Lifelink
// Whenever this creature attacks, you may sacrifice another creature or artifact. If you do, this creature gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COMET_CRAWLER,
        "Comet Crawler",
        "{2}{B}",
        &["Insect", "Horror"],
        2,
        3,
    )
    .with_keywords(&[Lifelink])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: artifact_or_creature().you_control().other(),
                },
                then: Some(Box::new(Effect::pump_self(2, 0))),
                otherwise: None,
            },
        )
        .with_text("Whenever this creature attacks, you may sacrifice another creature or artifact. If you do, this creature gets +2/+0 until end of turn."),
    )
}

use crate::helpers::*;
use crate::ids::AUTOMATED_WARFARE_SYSTEM;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};

// Automated Warfare System: Flying
// Whenever this creature attacks, you may sacrifice another creature or artifact. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AUTOMATED_WARFARE_SYSTEM,
        "Automated Warfare System",
        "{2}{B}",
        &["Construct"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_attacks(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Sacrifice {
                filter: artifact_or_creature().you_control().other(),
            },
            then: Some(Box::new(Effect::draw(1))),
            otherwise: None,
        })
        .with_text("Whenever this creature attacks, you may sacrifice another creature or artifact. If you do, draw a card."),
    )
}

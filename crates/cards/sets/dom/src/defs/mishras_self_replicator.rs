use crate::helpers::*;
use crate::ids::MISHRAS_SELF_REPLICATOR;
use mtg_engine_core::ability::{Ability, CopyExceptions};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};

// Mishra's Self-Replicator: Whenever you cast a historic spell, you may pay {1}. If you do, create a token that's a copy of this creature. (Artifacts, legendaries, and Sagas are historic.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MISHRAS_SELF_REPLICATOR,
        "Mishra's Self-Replicator",
        "{5}",
        &["Assembly-Worker"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            historic_spell_cast(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}"),
                    life: 0,
                },
                then: Some(Box::new(token_copy(
                    Objects::This,
                    CopyExceptions::default(),
                ))),
                otherwise: None,
            },
        )
        .with_text("Whenever you cast a historic spell, you may pay {1}. If you do, create a token that's a copy of this creature."),
    )
}

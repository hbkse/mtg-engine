use crate::helpers::*;
use crate::ids::ESOTERIC_DUPLICATOR;
use mtg_engine_core::ability::{Ability, CopyExceptions, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Esoteric Duplicator: Whenever you sacrifice this artifact or another artifact, you may pay {2}. If you do, at the beginning of the next end step, create a token that's a copy of that artifact.
// {2}, Sacrifice this artifact: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ESOTERIC_DUPLICATOR, "Esoteric Duplicator", "{2}{U}")
        .with_subtypes(&["Clue"])
        .with_ability(
            Ability::triggered(
                Trigger::sacrificed(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .you_control(),
                ),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{2}"),
                        life: 0,
                    },
                    // Rule 608.2h: the artifact as it last existed.
                    then: Some(Box::new(at_next_end_step(token_copy(
                        Objects::Triggering,
                        CopyExceptions::default(),
                    )))),
                    otherwise: None,
                },
            )
            .with_text("Whenever you sacrifice this artifact or another artifact, you may pay {2}. If you do, at the beginning of the next end step, create a token that's a copy of that artifact."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::SacrificeThis],
                vec![],
                Effect::draw(1),
            )
            .with_text("{2}, Sacrifice this artifact: Draw a card."),
        )
}

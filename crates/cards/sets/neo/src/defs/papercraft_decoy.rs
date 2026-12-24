use crate::helpers::*;
use crate::ids::PAPERCRAFT_DECOY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};

// Papercraft Decoy: When this creature leaves the battlefield, you may pay {2}. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PAPERCRAFT_DECOY, "Papercraft Decoy", "{2}", &["Frog"], 2, 1)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::triggered(
                Trigger::this_leaves(),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{2}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::draw(1))),
                    otherwise: None,
                },
            )
            .with_text("When this creature leaves the battlefield, you may pay {2}. If you do, draw a card."),
        )
}

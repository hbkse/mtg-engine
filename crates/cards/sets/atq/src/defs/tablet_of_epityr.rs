use crate::helpers::*;
use crate::ids::TABLET_OF_EPITYR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Tablet of Epityr: Whenever an artifact you control is put into a graveyard from the battlefield, you may pay {1}. If you do, you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TABLET_OF_EPITYR, "Tablet of Epityr", "{1}").with_ability(
        Ability::triggered(
            Trigger::dies(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .you_control(),
            ),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::gain_life(1))),
                otherwise: None,
            },
        )
        .with_text("Whenever an artifact you control is put into a graveyard from the battlefield, you may pay {1}. If you do, you gain 1 life."),
    )
}

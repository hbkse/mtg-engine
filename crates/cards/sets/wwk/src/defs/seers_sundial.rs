use crate::helpers::*;
use crate::ids::SEERS_SUNDIAL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Seer's Sundial: Landfall — Whenever a land you control enters, you may pay {2}. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SEERS_SUNDIAL, "Seer's Sundial", "{4}").with_ability(
        Ability::triggered(
            landfall(),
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
        .with_text("Landfall — Whenever a land you control enters, you may pay {2}. If you do, draw a card."),
    )
}

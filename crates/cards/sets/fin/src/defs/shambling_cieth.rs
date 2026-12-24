use crate::helpers::*;
use crate::ids::SHAMBLING_CIETH;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};

// Shambling Cie'th: This creature enters tapped.
// Whenever you cast a noncreature spell, you may pay {B}. If you do, return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHAMBLING_CIETH,
        "Shambling Cie'th",
        "{2}{B}",
        &["Mutant", "Horror"],
        3,
        3,
    )
    .with_ability(Ability::enters_tapped())
    // Rule 113.6: the ability works from the graveyard.
    .with_ability(
        Ability::triggered_from_graveyard(
            Trigger::casts(Who::You, noncreature_spell()),
            None,
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{B}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::ReturnToHand(Objects::This))),
                otherwise: None,
            },
        )
        .with_text("Whenever you cast a noncreature spell, you may pay {B}. If you do, return this card from your graveyard to your hand."),
    )
}

use crate::helpers::*;
use crate::ids::FURIOUS_FOREBEAR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};

// Furious Forebear: Whenever a creature you control dies while this card is in your graveyard, you may pay {1}{W}. If you do, return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FURIOUS_FOREBEAR,
        "Furious Forebear",
        "{1}{W}",
        &["Spirit", "Warrior"],
        3,
        1,
    )
    // Rule 113.6k: it works from the graveyard.
    .with_ability(
        Ability::triggered_from_graveyard(
            Trigger::dies(creatures_you_control()),
            None,
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}{W}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::ReturnToHand(Objects::This))),
                otherwise: None,
            },
        )
        .with_text("Whenever a creature you control dies while this card is in your graveyard, you may pay {1}{W}. If you do, return this card from your graveyard to your hand."),
    )
}

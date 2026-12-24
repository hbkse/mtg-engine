use crate::helpers::*;
use crate::ids::MASKED_ADMIRERS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Masked Admirers: When this creature enters, draw a card.
// Whenever you cast a creature spell, you may pay {G}{G}. If you do, return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MASKED_ADMIRERS,
        "Masked Admirers",
        "{2}{G}{G}",
        &["Elf", "Shaman"],
        3,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::draw(1)).with_text("When this creature enters, draw a card."),
    )
    .with_ability(
        // Rule 113.6k: it triggers from the graveyard.
        Ability::triggered_from_graveyard(
            Trigger::you_cast(ObjectFilter::spell().with_type(CardType::Creature)),
            None,
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{G}{G}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::ReturnToHand(Objects::This))),
                otherwise: None,
            },
        )
        .with_text("Whenever you cast a creature spell, you may pay {G}{G}. If you do, return this card from your graveyard to your hand."),
    )
}

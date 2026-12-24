use crate::helpers::*;
use crate::ids::REDTOOTH_VANGUARD;
use mtg_engine_core::ability::Keyword::Trample;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Redtooth Vanguard: Trample
// Whenever an enchantment you control enters, you may pay {2}. If you do, return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        REDTOOTH_VANGUARD,
        "Redtooth Vanguard",
        "{1}{G}",
        &["Elf", "Warrior"],
        3,
        1,
    )
    .with_keywords(&[Trample])
    .with_ability(
        // Rule 113.6k: it works from the graveyard.
        Ability::triggered_from_graveyard(
            Trigger::enters(
                ObjectFilter::permanent()
                    .with_type(CardType::Enchantment)
                    .you_control(),
            ),
            None,
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{2}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::ReturnToHand(Objects::This))),
                otherwise: None,
            },
        )
        .with_text("Whenever an enchantment you control enters, you may pay {2}. If you do, return this card from your graveyard to your hand."),
    )
}

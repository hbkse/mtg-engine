use crate::helpers::*;
use crate::ids::LINGERING_PHANTOM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};

// Lingering Phantom: Whenever you cast a historic spell, you may pay {B}. If you do, return this card from your graveyard to your hand. (Artifacts, legendaries, and Sagas are historic.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LINGERING_PHANTOM,
        "Lingering Phantom",
        "{5}{B}",
        &["Spirit"],
        5,
        4,
    )
    .with_ability(
        Ability::triggered_from_graveyard(
            historic_spell_cast(),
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
        .with_text("Whenever you cast a historic spell, you may pay {B}. If you do, return this card from your graveyard to your hand."),
    )
}

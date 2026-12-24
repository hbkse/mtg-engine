use crate::helpers::*;
use crate::ids::GABRIEL_LORCA_MIRROR_MENACE;
use mtg_engine_core::ability::{Ability, Keyword::Menace, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};

// Gabriel Lorca, Mirror Menace: Menace
// Whenever you face a dilemma, you may pay {B}. If you do, return this card from your graveyard to your hand. (You face a dilemma as you choose one or more modes for a spell or ability.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GABRIEL_LORCA_MIRROR_MENACE,
        "Gabriel Lorca, Mirror Menace",
        "{4}{B}",
        &["Human", "Rogue", "Officer"],
        5,
        4,
    )
    .legendary()
    .with_keywords(&[Menace])
    .with_ability(
        // Rules 113.6k / 700.17: it works from the graveyard.
        Ability::triggered_from_graveyard(
            Trigger::faces_dilemma(Who::You),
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
        .with_text("Whenever you face a dilemma, you may pay {B}. If you do, return this card from your graveyard to your hand."),
    )
}

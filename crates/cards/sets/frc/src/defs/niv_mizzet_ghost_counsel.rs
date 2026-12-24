use crate::helpers::*;
use crate::ids::NIV_MIZZET_GHOST_COUNSEL;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, ResolutionCost};

// Niv-Mizzet, Ghost Counsel: Flying
// Whenever you gain life, you may pay that much life. If you do, draw that many cards.
// {T}: Each opponent loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NIV_MIZZET_GHOST_COUNSEL,
        "Niv-Mizzet, Ghost Counsel",
        "{2}{W}{W}{B}{B}",
        &["Spirit", "Dragon"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            // Rule 119.9: once for each life-gaining event.
            Trigger::gains_life(Who::You, false),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Life {
                    amount: Amount::EventAmount,
                },
                then: Some(Box::new(Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::EventAmount,
                })),
                otherwise: None,
            },
        )
        .with_text(
            "Whenever you gain life, you may pay that much life. If you do, draw that many cards.",
        ),
    )
    .with_ability(
        Ability::activated(vec![Cost::Tap], vec![], drain(1))
            .with_text("{T}: Each opponent loses 1 life and you gain 1 life."),
    )
}

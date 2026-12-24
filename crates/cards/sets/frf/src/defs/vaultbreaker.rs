use crate::ids::VAULTBREAKER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Vaultbreaker: Whenever this creature attacks, you may discard a card. If you do, draw a card.
// Dash {2}{R} (You may cast this spell for its dash cost. If you do, it gains haste, and it's returned from the battlefield to its owner's hand at the beginning of the next end step.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VAULTBREAKER,
        "Vaultbreaker",
        "{3}{R}",
        &["Orc", "Rogue"],
        4,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Discard { count: 1 },
                then: Some(Box::new(Effect::draw(1))),
                otherwise: None,
            },
        )
        .with_text(
            "Whenever this creature attacks, you may discard a card. If you do, draw a card.",
        ),
    )
    .dash("{2}{R}")
}

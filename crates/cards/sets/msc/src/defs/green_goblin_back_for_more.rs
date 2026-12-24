use crate::helpers::*;
use crate::ids::GREEN_GOBLIN_BACK_FOR_MORE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::turn::Step;

// Green Goblin, Back for More: Flying, menace
// At the beginning of combat on your turn, you may discard a card. If you do, each opponent discards a card.
// Mayhem {3}{B}{B} (You may cast this card from your graveyard for {3}{B}{B} if you discarded it this turn. Timing rules still apply.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GREEN_GOBLIN_BACK_FOR_MORE,
        "Green Goblin, Back for More",
        "{3}{B}{B}",
        &["Goblin", "Human", "Villain"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Menace])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Discard { count: 1 },
                then: Some(Box::new(discard_for(1, PlayerRef::EachOpponent))),
                otherwise: None,
            },
        )
        .with_text("At the beginning of combat on your turn, you may discard a card. If you do, each opponent discards a card."),
    )
    .with_ability(Ability::mayhem("{3}{B}{B}"))
}

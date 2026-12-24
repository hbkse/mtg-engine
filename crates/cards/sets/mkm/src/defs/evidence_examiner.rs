use crate::ids::EVIDENCE_EXAMINER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::turn::Step;

// Evidence Examiner: At the beginning of combat on your turn, you may collect evidence 4. (Exile cards with total mana value 4 or greater from your graveyard.)
// Whenever you collect evidence, investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EVIDENCE_EXAMINER,
        "Evidence Examiner",
        "{G}{U}",
        &["Merfolk", "Detective"],
        2,
        2,
    )
    .with_ability(
        // Rules 118.12 / 701.59a: collecting is its own reward (the other
        // ability triggers on it).
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::collect_evidence(4),
                then: None,
                otherwise: None,
            },
        )
        .with_text("At the beginning of combat on your turn, you may collect evidence 4."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::collects_evidence(Who::You),
            vec![],
            Effect::investigate(),
        )
        .with_text("Whenever you collect evidence, investigate."),
    )
}

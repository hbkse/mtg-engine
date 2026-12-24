use crate::helpers::*;
use crate::ids::SURVEILLANCE_MONITOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};

// Surveillance Monitor: When this creature enters, you may collect evidence 4. (Exile cards with total mana value 4 or greater from your graveyard.)
// Whenever you collect evidence, create a 1/1 colorless Thopter artifact creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SURVEILLANCE_MONITOR,
        "Surveillance Monitor",
        "{3}{U}",
        &["Vedalken", "Detective"],
        3,
        3,
    )
    .with_ability(
        // Rules 118.12 / 701.59a: collecting is its own reward (the other
        // ability triggers on it).
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::collect_evidence(4),
                then: None,
                otherwise: None,
            },
        )
        .with_text("When this creature enters, you may collect evidence 4."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::collects_evidence(Who::You),
            vec![],
            Effect::create_tokens(token("mkm", token_ids::THOPTER_1_1_COLORLESS), 1),
        )
        .with_text("Whenever you collect evidence, create a 1/1 colorless Thopter artifact creature token with flying."),
    )
}

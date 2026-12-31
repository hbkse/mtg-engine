use crate::helpers::*;
use crate::ids::ONI_CULT_ANVIL;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Oni-Cult Anvil: Whenever one or more artifacts you control leave the battlefield during your turn, create a 1/1 colorless Construct artifact creature token. This ability triggers only once each turn.
// {T}, Sacrifice an artifact: This artifact deals 1 damage to each opponent. You gain 1 life.
pub fn card() -> CardDefinition {
    let artifact = || ObjectFilter::permanent().with_type(CardType::Artifact);
    CardDefinition::artifact(ONI_CULT_ANVIL, "Oni-Cult Anvil", "{B}{R}")
        .with_ability(
            Ability::triggered_if(
                Trigger::OneOrMore(EventFilter::leaves_battlefield(artifact().you_control())),
                Condition::YourTurn,
                vec![],
                Effect::create_tokens(token("neo", token_ids::CONSTRUCT_1_1_COLORLESS_ARTIFACT), 1),
            )
            .triggers_only_once_each_turn()
            .with_text("Whenever one or more artifacts you control leave the battlefield during your turn, create a 1/1 colorless Construct artifact creature token. This ability triggers only once each turn."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::Tap, Cost::SacrificeMatching(artifact())],
                vec![],
                ping_each_opponent_and_gain(),
            )
            .with_text("{T}, Sacrifice an artifact: This artifact deals 1 damage to each opponent. You gain 1 life."),
        )
}

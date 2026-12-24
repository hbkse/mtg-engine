use crate::helpers::*;
use crate::ids::SPITEFUL_BANDITRY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Spiteful Banditry: When this enchantment enters, it deals X damage to each creature.
// Whenever one or more creatures your opponents control die, you create a Treasure token. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SPITEFUL_BANDITRY, "Spiteful Banditry", "{X}{R}{R}")
    .with_ability(
        Ability::when_enters(Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Each(ObjectFilter::creature()),
            amount: Amount::X,
        })
        .with_text("When this enchantment enters, it deals X damage to each creature."),
    )
    .with_ability(
        Ability::triggered_once_per_turn(
            Trigger::OneOrMore(EventFilter::dies(opponents_creatures())),
            vec![],
            Effect::create_tokens(token("ltr", token_ids::TREASURE), 1),
        )
        .with_text("Whenever one or more creatures your opponents control die, you create a Treasure token. This ability triggers only once each turn."),
    )
}

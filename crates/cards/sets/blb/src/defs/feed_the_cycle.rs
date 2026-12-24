use crate::helpers::*;
use crate::ids::FEED_THE_CYCLE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Feed the Cycle: As an additional cost to cast this spell, forage or pay {B}. (To forage, exile three cards from your graveyard or sacrifice a Food.)
// Destroy target creature or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FEED_THE_CYCLE, "Feed the Cycle", "{1}{B}")
        .with_ability(Ability::AdditionalCost(Cost::ForageOrPay {
            mana: cost("{B}"),
        }))
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::permanent().any_type(&[CardType::Creature, CardType::Planeswalker]),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
}

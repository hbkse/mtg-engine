use crate::ids::BITTER_TRIUMPH;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Bitter Triumph: As an additional cost to cast this spell, discard a card or pay 3 life.
// Destroy target creature or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BITTER_TRIUMPH, "Bitter Triumph", "{1}{B}")
        // Rules 118.8 / 701.9a / 119.4.
        .with_ability(Ability::AdditionalCost(Cost::DiscardOrLife {
            filter: ObjectFilter::card_in_hand(),
            life: 3,
        }))
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::permanent().any_type(&[CardType::Creature, CardType::Planeswalker]),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
}

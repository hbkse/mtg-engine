use crate::ids::LANDS_EDGE;
use mtg_engine_core::ability::{Ability, Activator, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Land's Edge: Discard a card: If the discarded card was a land card, this enchantment deals 2 damage to target player or planeswalker. Any player may activate this ability.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(LANDS_EDGE, "Land's Edge", "{1}{R}{R}")
        .with_supertype(mtg_engine_core::card::Supertype::World)
        .with_ability(
            Ability::activated(
                vec![Cost::DiscardCard],
                vec![TargetSpec::player_or_planeswalker()],
                Effect::when(
                    Condition::Matches {
                        what: Objects::DiscardedForCost,
                        filter: ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Land),
                    },
                    Effect::damage(2, 0),
                ),
            )
            .activated_by(Activator::AnyPlayer)
            .with_text("Discard a card: If the discarded card was a land card, this enchantment deals 2 damage to target player or planeswalker. Any player may activate this ability."),
        )
}

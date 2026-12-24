use crate::ids::IN_THE_EYE_OF_CHAOS;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// In the Eye of Chaos: Whenever a player casts an instant spell, counter it unless that player pays {X}, where X is its mana value.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(IN_THE_EYE_OF_CHAOS, "In the Eye of Chaos", "{2}{U}")
        .with_supertype(mtg_engine_core::card::Supertype::World)
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::Any, ObjectFilter::spell().with_type(CardType::Instant)),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Triggering,
                    cost: ResolutionCost::ManaAmount {
                        amount: Amount::Quantity {
                            of: Objects::Triggering,
                            what: Quantity::ManaValue,
                        },
                    },
                    then: None,
                    otherwise: Some(Box::new(Effect::counter(Objects::Triggering))),
                },
            )
            .with_text("Whenever a player casts an instant spell, counter it unless that player pays {X}, where X is its mana value."),
        )
}

use crate::ids::INVOKE_PREJUDICE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, Predicate, SharedQuality};

// Invoke Prejudice: Whenever an opponent casts a creature spell that doesn't share a color with a creature you control, counter that spell unless that player pays {X}, where X is its mana value.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(INVOKE_PREJUDICE, "Invoke Prejudice", "{U}{U}{U}{U}").with_ability(
        Ability::triggered(
            Trigger::casts(
                Who::Opponent,
                ObjectFilter::spell()
                    .with_type(CardType::Creature)
                    .with(!Predicate::Shares {
                        quality: SharedQuality::Color,
                        with: Box::new(ObjectFilter::creature().you_control()),
                        same_controller: false,
                        with_each: false,
                    }),
            ),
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
        .with_text("Whenever an opponent casts a creature spell that doesn't share a color with a creature you control, counter that spell unless that player pays {X}, where X is its mana value."),
    )
}

use crate::ids::VILE_CONSUMPTION;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Vile Consumption: All creatures have "At the beginning of your upkeep, sacrifice this creature unless you pay 1 life."
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(VILE_CONSUMPTION, "Vile Consumption", "{1}{U}{B}")
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::creature(),
        // "Your" is the creature's controller.
        ability: Box::new(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Life {
                        amount: Amount::Fixed(1),
                    },
                    then: None,
                    otherwise: Some(Box::new(Effect::sacrifice(Objects::This))),
                },
            )
            .with_text(
                "At the beginning of your upkeep, sacrifice this creature unless you pay 1 life.",
            ),
        ),
    }))
}

use crate::helpers::*;
use crate::ids::SUNKEN_CITY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Sunken City: At the beginning of your upkeep, sacrifice this enchantment unless you pay {U}{U}.
// Blue creatures get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SUNKEN_CITY, "Sunken City", "{U}{U}")
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{U}{U}"),
                        life: 0,
                    },
                    then: None,
                    otherwise: Some(Box::new(Effect::sacrifice(Objects::This))),
                },
            )
            .with_text(
                "At the beginning of your upkeep, sacrifice this enchantment unless you pay {U}{U}.",
            ),
        )
        .with_ability(Ability::anthem(
            ObjectFilter::creature().color(Color::Blue),
            1,
            1,
        ))
}

use crate::helpers::*;
use crate::ids::MAGUS_OF_THE_TABERNACLE;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Magus of the Tabernacle: All creatures have "At the beginning of your upkeep, sacrifice this creature unless you pay {1}."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAGUS_OF_THE_TABERNACLE,
        "Magus of the Tabernacle",
        "{3}{W}",
        &["Human", "Wizard"],
        2,
        6,
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::creature(),
        // "Your" is the creature's controller.
        ability: Box::new(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{1}"),
                        life: 0,
                    },
                    then: None,
                    otherwise: Some(Box::new(Effect::sacrifice(Objects::This))),
                },
            )
            .with_text(
                "At the beginning of your upkeep, sacrifice this creature unless you pay {1}.",
            ),
        ),
    }))
}

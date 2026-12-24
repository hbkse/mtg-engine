use crate::ids::LITHOPHAGE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Lithophage: At the beginning of your upkeep, sacrifice this creature unless you sacrifice a Mountain.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LITHOPHAGE, "Lithophage", "{3}{R}{R}", &["Insect"], 7, 7)
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                // Rule 118.12: "unless" a cost paid as the ability resolves.
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Sacrifice {
                        filter: ObjectFilter::permanent()
                            .subtype("Mountain")
                            .you_control(),
                    },
                    then: None,
                    otherwise: Some(Box::new(Effect::sacrifice(Objects::This))),
                },
            )
            .with_text("At the beginning of your upkeep, sacrifice this creature unless you sacrifice a Mountain."),
        )
}

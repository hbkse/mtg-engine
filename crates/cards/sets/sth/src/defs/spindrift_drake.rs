use crate::helpers::*;
use crate::ids::SPINDRIFT_DRAKE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};

// Spindrift Drake: Flying
// At the beginning of your upkeep, sacrifice this creature unless you pay {U}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SPINDRIFT_DRAKE, "Spindrift Drake", "{U}", &["Drake"], 2, 1)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{U}"),
                        life: 0,
                    },
                    then: None,
                    otherwise: Some(Box::new(Effect::sacrifice(Objects::This))),
                },
            )
            .with_text(
                "At the beginning of your upkeep, sacrifice this creature unless you pay {U}.",
            ),
        )
}

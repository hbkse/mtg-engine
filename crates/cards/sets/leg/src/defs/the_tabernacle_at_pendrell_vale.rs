use crate::helpers::*;
use crate::ids::THE_TABERNACLE_AT_PENDRELL_VALE;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// The Tabernacle at Pendrell Vale: All creatures have "At the beginning of your upkeep, destroy this creature unless you pay {1}."
pub fn card() -> CardDefinition {
    CardDefinition::land(
        THE_TABERNACLE_AT_PENDRELL_VALE,
        "The Tabernacle at Pendrell Vale",
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::creature(),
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
                    otherwise: Some(Box::new(Effect::Destroy(Objects::This))),
                },
            )
            .with_text(
                "At the beginning of your upkeep, destroy this creature unless you pay {1}.",
            ),
        ),
    }))
}

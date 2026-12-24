use crate::helpers::*;
use crate::ids::JUNUN_EFREET;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};

// Junún Efreet: Flying
// At the beginning of your upkeep, sacrifice this creature unless you pay {B}{B}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(JUNUN_EFREET, "Junún Efreet", "{1}{B}{B}", &["Efreet"], 3, 3)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{B}{B}"),
                        life: 0,
                    },
                    then: None,
                    otherwise: Some(Box::new(Effect::sacrifice(Objects::This))),
                },
            )
            .with_text(
                "At the beginning of your upkeep, sacrifice this creature unless you pay {B}{B}.",
            ),
        )
}

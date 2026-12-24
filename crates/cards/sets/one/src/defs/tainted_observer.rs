use crate::helpers::*;
use crate::ids::TAINTED_OBSERVER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};

// Tainted Observer: Flying
// Toxic 1 (Players dealt combat damage by this creature also get a poison counter.)
// Whenever another creature you control enters, you may pay {2}. If you do, proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TAINTED_OBSERVER,
        "Tainted Observer",
        "{1}{G}{U}",
        &["Phyrexian", "Bird"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::toxic(1))
    .with_ability(
        Ability::triggered(
            another_creature_enters(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{2}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::Proliferate)),
                otherwise: None,
            },
        )
        .with_text("Whenever another creature you control enters, you may pay {2}. If you do, proliferate."),
    )
}

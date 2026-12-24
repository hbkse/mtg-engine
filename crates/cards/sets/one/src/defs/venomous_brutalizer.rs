use crate::helpers::*;
use crate::ids::VENOMOUS_BRUTALIZER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};

// Venomous Brutalizer: Toxic 3 (Players dealt combat damage by this creature also get three poison counters.)
// When this creature enters, you may pay {1}{G}. If you do, proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VENOMOUS_BRUTALIZER,
        "Venomous Brutalizer",
        "{2}{G}{G}",
        &["Phyrexian", "Knight"],
        4,
        4,
    )
    .with_ability(Ability::toxic(3))
    .with_ability(
        Ability::when_enters(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Mana {
                mana: cost("{1}{G}"),
                life: 0,
            },
            then: Some(Box::new(Effect::Proliferate)),
            otherwise: None,
        })
        .with_text("When this creature enters, you may pay {1}{G}. If you do, proliferate."),
    )
}

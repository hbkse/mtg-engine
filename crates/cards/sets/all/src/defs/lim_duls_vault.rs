use crate::helpers::*;
use crate::ids::LIM_DULS_VAULT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, Effect, LibraryPosition, Objects, PlayerRef, ResolutionCost,
};

// Lim-Dûl's Vault: Look at the top five cards of your library. As many times as you choose, you may pay 1 life, put those cards on the bottom of your library in any order, then look at the top five cards of your library. Then shuffle and put the last cards you looked at this way on top in any order.
pub fn card() -> CardDefinition {
    let look = || {
        Effect::seq(vec![
            Effect::call(
                "looked at",
                Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(5)),
                },
            ),
            Effect::LookAt {
                what: Objects::named("looked at"),
                player: PlayerRef::Controller,
            },
        ])
    };
    let put = |position| Effect::PutIntoLibrary {
        what: Objects::named("looked at"),
        position,
    };
    CardDefinition::instant(LIM_DULS_VAULT, "Lim-Dûl's Vault", "{U}{B}").spell(
        // Rule 608.2c: "as many times as you choose".
        vec![],
        Effect::seq(vec![
            look(),
            Effect::Process(Box::new(Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Life {
                    amount: Amount::Fixed(1),
                },
                then: Some(Box::new(Effect::seq(vec![
                    put(LibraryPosition::BottomInAnyOrder),
                    look(),
                    Effect::RepeatProcess,
                ]))),
                otherwise: None,
            })),
            Effect::Shuffle {
                player: PlayerRef::Controller,
            },
            put(LibraryPosition::TopInAnyOrder),
        ]),
    )
}

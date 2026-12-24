use crate::helpers::*;
use crate::ids::TAUNT_FROM_THE_RAMPART;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Taunt from the Rampart: Goad all creatures your opponents control. Until your next turn, those creatures can't block. (Until your next turn, those creatures attack each combat if able and attack a player other than you if able.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        TAUNT_FROM_THE_RAMPART,
        "Taunt from the Rampart",
        "{3}{R}{W}",
    )
    .spell(
        vec![],
        Effect::seq(vec![
            Effect::goad(Objects::Matching(opponents_creatures())),
            Effect::UntilYourNextTurn(Box::new(Effect::restrict(
                Objects::named(mtg_engine_core::mechanics::goad::GOADED),
                Restriction::CantBlock,
            ))),
        ]),
    )
}

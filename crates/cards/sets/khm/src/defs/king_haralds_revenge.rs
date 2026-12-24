use crate::helpers::*;
use crate::ids::KING_HARALDS_REVENGE;
use mtg_engine_core::ability::{Keyword::*, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// King Harald's Revenge: Until end of turn, target creature gets +1/+1 for each creature you control and gains trample. It must be blocked this turn if able.
pub fn card() -> CardDefinition {
    let n = || count(creatures_you_control());
    CardDefinition::sorcery(KING_HARALDS_REVENGE, "King Harald's Revenge", "{2}{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Pump {
                what: Objects::Target(0),
                power: n(),
                toughness: n(),
            },
            Effect::gain_keyword(Objects::Target(0), Trample),
            Effect::restrict(Objects::Target(0), Restriction::must_be_blocked_if_able()),
        ]),
    )
}

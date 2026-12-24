use crate::helpers::*;
use crate::ids::BALANCE;
use mtg_engine_core::card::CardDefinition;

// Balance: Each player chooses a number of lands they control equal to the number of lands controlled by the player who controls the fewest, then sacrifices the rest. Players discard cards and sacrifice creatures the same way.
//
// Two players: "the fewest" is the smaller of your count and your
// opponent's. The active player chooses first, then the other, knowing that
// (rules 101.4, 608.2e); the choices happen before any sacrifice or discard.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BALANCE, "Balance", "{1}{W}").spell(vec![], balance())
}

use crate::helpers::*;
use crate::ids::MAGUS_OF_THE_BALANCE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Magus of the Balance: {4}{W}, {T}, Sacrifice this creature: Each player chooses a number of lands they control equal to the number of lands controlled by the player who controls the fewest, then sacrifices the rest. Players discard cards and sacrifice creatures the same way.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MAGUS_OF_THE_BALANCE, "Magus of the Balance", "{1}{W}", &["Human", "Wizard"], 2, 2).with_ability(
        Ability::activated(
            vec![mana("{4}{W}"), Cost::Tap, Cost::SacrificeThis],
            vec![],
            balance(),
        )
        .with_text("{4}{W}, {T}, Sacrifice this creature: Each player chooses a number of lands they control equal to the number of lands controlled by the player who controls the fewest, then sacrifices the rest. Players discard cards and sacrifice creatures the same way."),
    )
}

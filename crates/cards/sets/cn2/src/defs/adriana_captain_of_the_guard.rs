use crate::helpers::*;
use crate::ids::ADRIANA_CAPTAIN_OF_THE_GUARD;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// Adriana, Captain of the Guard: Melee (Whenever this creature attacks, it gets +1/+1 until end of turn for each opponent you attacked this combat.)
// Other creatures you control have melee. (If a creature has multiple instances of melee, each triggers separately.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ADRIANA_CAPTAIN_OF_THE_GUARD,
        "Adriana, Captain of the Guard",
        "{3}{R}{W}",
        &["Human", "Knight"],
        4,
        4,
    )
    .legendary()
    .with_ability(Ability::melee())
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: creatures_you_control().other(),
        ability: Box::new(Ability::melee()),
    }))
}

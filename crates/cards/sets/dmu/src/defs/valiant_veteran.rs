use crate::helpers::*;
use crate::ids::VALIANT_VETERAN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Valiant Veteran: Other Soldiers you control get +1/+1.
// {3}{W}{W}, Exile this card from your graveyard: Put a +1/+1 counter on each Soldier you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VALIANT_VETERAN,
        "Valiant Veteran",
        "{1}{W}",
        &["Kor", "Soldier"],
        2,
        2,
    )
    .with_ability(Ability::anthem(
        ObjectFilter::permanent().you_control().subtype("Soldier").other(),
        1,
        1,
    ))
    .with_ability(graveyard_ability(
        vec![mana("{3}{W}{W}"), Cost::ExileThis],
        plus_one_counter_on(Objects::Matching(
            ObjectFilter::permanent().you_control().subtype("Soldier"),
        )),
        None,
        "{3}{W}{W}, Exile this card from your graveyard: Put a +1/+1 counter on each Soldier you control.",
    ))
}

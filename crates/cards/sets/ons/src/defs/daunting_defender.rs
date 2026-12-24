use crate::helpers::*;
use crate::ids::DAUNTING_DEFENDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Daunting Defender: If a source would deal damage to a Cleric creature you control, prevent 1 of that damage.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DAUNTING_DEFENDER,
        "Daunting Defender",
        "{4}{W}",
        &["Human", "Cleric"],
        3,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::Prevent {
        combat: None,
        to: Some(creatures_of_type("Cleric").you_control()),
        to_player: None,
        from: None,
        amount: PreventionAmount::N(Amount::Fixed(1)),
        then: None,
    }))
}

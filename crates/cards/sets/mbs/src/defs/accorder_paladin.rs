use crate::ids::ACCORDER_PALADIN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Accorder Paladin: Battle cry (Whenever this creature attacks, each other attacking creature gets +1/+0 until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ACCORDER_PALADIN,
        "Accorder Paladin",
        "{1}{W}",
        &["Human", "Knight"],
        3,
        1,
    )
    .with_ability(Ability::battle_cry())
}

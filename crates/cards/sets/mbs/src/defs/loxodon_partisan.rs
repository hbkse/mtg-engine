use crate::ids::LOXODON_PARTISAN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Loxodon Partisan: Battle cry (Whenever this creature attacks, each other attacking creature gets +1/+0 until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LOXODON_PARTISAN,
        "Loxodon Partisan",
        "{4}{W}",
        &["Elephant", "Soldier"],
        3,
        4,
    )
    .with_ability(Ability::battle_cry())
}

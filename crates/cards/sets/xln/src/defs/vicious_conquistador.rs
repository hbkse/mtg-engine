use crate::helpers::*;
use crate::ids::VICIOUS_CONQUISTADOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Vicious Conquistador: Whenever this creature attacks, each opponent loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VICIOUS_CONQUISTADOR,
        "Vicious Conquistador",
        "{B}",
        &["Vampire", "Soldier"],
        1,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            lose(1, PlayerRef::EachOpponent),
        )
        .with_text("Whenever this creature attacks, each opponent loses 1 life."),
    )
}

use crate::helpers::*;
use crate::ids::FUMING_EFFIGY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Fuming Effigy: Whenever one or more cards leave your graveyard, this creature deals 1 damage to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FUMING_EFFIGY, "Fuming Effigy", "{3}{R}", &["Spirit"], 4, 3)
        .with_ability(
            Ability::triggered(cards_leave_your_graveyard(), vec![], damage_each_opponent(1))
                .with_text("Whenever one or more cards leave your graveyard, this creature deals 1 damage to each opponent."),
        )
}

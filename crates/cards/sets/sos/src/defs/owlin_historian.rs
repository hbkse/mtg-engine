use crate::helpers::*;
use crate::ids::OWLIN_HISTORIAN;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Owlin Historian: Flying
// When this creature enters, surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
// Whenever one or more cards leave your graveyard, this creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(OWLIN_HISTORIAN, "Owlin Historian", "{2}{W}", &["Bird", "Cleric"], 2, 3)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::when_enters(Effect::surveil(1))
                .with_text("When this creature enters, surveil 1."),
        )
        .with_ability(
            Ability::triggered(cards_leave_your_graveyard(), vec![], Effect::pump_self(1, 1))
                .with_text("Whenever one or more cards leave your graveyard, this creature gets +1/+1 until end of turn."),
        )
}
